//! `resolve` — does each control a rule names exist, and does anything run it?
//!
//! A `partial` or `graduated` rule names the artefacts that hold it —
//! `hook:no-anyhow-in-lib`, `test:…`, `gate:…` — and those names are the
//! deterministic half of the whole harness. `relearn verify` proves the
//! instruction layer matches its source and says nothing about them, so a hook
//! deleted from disk, or present and registered for no event, left its rule
//! announcing *"Also enforced by"* into five instruction layers with nothing
//! behind it: `[R:wired-artifact]`, unchecked across the corpus.
//!
//! Resolution is pure. The caller reads what the [`ControlMap`] says to read
//! into a [`Snapshot`] (`fsio::snapshot`) and a settings file into a
//! [`HookRegistry`]; this module decides. Every control occurrence gets exactly
//! one [`Verdict`] from a closed set, and the run's [`Outcome`] is an
//! exhaustive fold over them in which `UNCHECKABLE` can never become a pass —
//! a disarmed check exits 2, the repository's existing convention
//! (`[R:verdict-survives-the-channel]`).
//!
//! **Must NOT:** perform I/O, or be reachable from `build`/`verify`. Bare
//! `verify` runs on every push, and a check that needs other repositories
//! would make that gate depend on what happens to be cloned beside it.

mod map;
mod pack;
mod scan;
mod settings;

use std::collections::BTreeMap;
use std::fmt;

pub use map::{
    Artefact, ChainProblem, ControlId, ControlMap, Ident, InvokerChain, Location, MapError,
    ModuleLevel, ModuleParent, PackPlace, PathProblem, Proposal, Reach, RelPath, RootName,
    ShapeProblem,
};
pub use pack::{
    CASE_RUNNER, ControlsPack, Covers, Disagreement, Gap, Language, LanguageError, LanguagePack,
    PackFault, PackRow, RowProblem, TABLE, TableError,
};
pub use settings::{HookRegistry, SettingsError};

use crate::library::{Library, Validated};
use crate::rule::{Control, Emittability, Rule, RuleTag};
use scan::TestMark;

/// What was on disk at one `(root, path)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// Nothing there.
    Absent,
    /// A file, as text.
    File(String),
    /// A directory: every `.rs` file under it, as `(path below the root, text)`.
    Tree(Vec<(String, String)>),
}

/// What the caller supplied and read: which roots exist on this machine, and
/// what was at each path the map names under them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    roots: BTreeMap<RootName, BTreeMap<RelPath, Found>>,
    pack: ControlsPack,
}

impl Snapshot {
    /// A snapshot with no roots supplied.
    #[must_use]
    pub fn new() -> Self {
        Snapshot::default()
    }

    /// Record that a root was supplied.
    pub fn supply(&mut self, root: RootName) {
        self.roots.entry(root).or_default();
    }

    /// Record what was found at a path under a root. Ignored for a root that
    /// was not supplied: what is "found" in a repository nobody pointed at is
    /// not evidence.
    pub fn record(&mut self, root: &RootName, path: RelPath, found: Found) {
        if let Some(paths) = self.roots.get_mut(root) {
            paths.insert(path, found);
        }
    }

    /// Record the controls pack the map names. Until this is called the pack
    /// holds nothing, so a control from it reads `UNMAPPED`, never wired.
    pub fn supply_pack(&mut self, pack: ControlsPack) {
        self.pack = pack;
    }

    /// The controls pack as read.
    #[must_use]
    pub fn pack(&self) -> &ControlsPack {
        &self.pack
    }

    /// What was at a path, or `None` when its root was not supplied. A
    /// supplied root that holds no record for the path reads as
    /// [`Found::Absent`]: a snapshot that did not look cannot claim the
    /// artefact is there, so the error runs toward `MISSING`, never toward a
    /// pass.
    fn at(&self, root: &RootName, path: &RelPath) -> Option<&Found> {
        const ABSENT: &Found = &Found::Absent;
        self.roots
            .get(root)
            .map(|paths| paths.get(path).unwrap_or(ABSENT))
    }
}

/// The evidence a wired control was accepted on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wired {
    /// The settings file registers the hook script.
    Registered,
    /// The test function carries `#[test]` and no `#[ignore]`, in this file.
    RunsAsTest(String),
    /// The test file holds a test the harness runs.
    HoldsTests,
    /// Every link of the invoker chain references the next, and the last
    /// references the gate.
    InvokedBy(InvokerChain),
    /// Its hit and clean cases are in the controls pack and a gate runs them.
    /// Proved there, and no more: whether a project installed it is not known.
    ProvedOnItsCases(Vec<Language>),
}

/// Why an artefact that exists is not wired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotWired {
    /// No registered hook command runs the script.
    NotRegistered,
    /// The function has no test attribute, so the harness never runs it.
    NotATest(String),
    /// The test is `#[ignore]`d, so the default run skips it.
    Ignored(String),
    /// The file holds no test the harness runs by default.
    NoTests,
    /// The file holds tests, and no module declares it, so it is never
    /// compiled: `mod <module>;` is in none of the parent's files.
    NotDeclared {
        /// The first module level nobody declares.
        module: String,
        /// Where its declaration was looked for.
        parent: ModuleParent,
    },
    /// A link of the chain exists and does not reference what follows it: the
    /// next link, or for the last link the gate.
    NotInvoked {
        /// The link that does not reference it.
        by: RelPath,
        /// What it was expected to reference.
        missing: String,
    },
    /// The invoker the map names is not there.
    InvokerAbsent(RelPath),
    /// The controls pack has its row and not its evidence.
    NoEvidence(Language, Gap),
}

/// Why a control could not be checked at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uncheckable {
    /// The control lives under a root nobody supplied.
    RootNotSupplied(RootName),
    /// A hook script exists, and no settings file was given to say whether it
    /// is registered.
    SettingsNotSupplied,
    /// A test file with no `src/` or `tests/` directory above it: where its
    /// crate starts, and so what must declare it, cannot be told.
    NoCrateRoot(RelPath),
}

/// The verdict on one control — a closed set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The artefact exists and something runs it.
    ResolvedAndWired(Wired),
    /// The artefact exists and nothing runs it.
    ResolvedNotWired(NotWired),
    /// The root was supplied and the artefact is not in it.
    Missing,
    /// It could not be checked. Never a pass.
    Uncheckable(Uncheckable),
    /// The map does not say where it lives, or for a control from the pack, no
    /// row there says it holds this rule.
    Unmapped,
    /// The control is in the pack, and the pack and the rule's status say
    /// different things about how much of the rule it holds.
    Disagrees(Disagreement),
}

/// What a run of verdicts amounts to, for a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// Every control resolved and is wired.
    Pass,
    /// Something could not be checked, and nothing definitely failed. Exit 2.
    Disarmed,
    /// Something is missing, unwired, unmapped, or mapped to nothing. Exit 1.
    Fail,
}

impl Verdict {
    /// The label a table prints and a script greps.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Verdict::ResolvedAndWired(_) => "RESOLVED_AND_WIRED",
            Verdict::ResolvedNotWired(_) => "RESOLVED_NOT_WIRED",
            Verdict::Missing => "MISSING",
            Verdict::Uncheckable(_) => "UNCHECKABLE",
            Verdict::Unmapped => "UNMAPPED",
            Verdict::Disagrees(_) => "COVERAGE_DISAGREES",
        }
    }

    /// What this verdict means to a gate. Exhaustive, so a new verdict cannot
    /// compile until somebody decides whether it passes.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        match self {
            Verdict::ResolvedAndWired(_) => Outcome::Pass,
            Verdict::Uncheckable(_) => Outcome::Disarmed,
            Verdict::ResolvedNotWired(_)
            | Verdict::Missing
            | Verdict::Unmapped
            | Verdict::Disagrees(_) => Outcome::Fail,
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::ResolvedAndWired(Wired::Registered) => {
                f.write_str("registered as a hook in the settings file")
            }
            Verdict::ResolvedAndWired(Wired::RunsAsTest(file)) => {
                write!(f, "a test the harness runs, in {file}")
            }
            Verdict::ResolvedAndWired(Wired::HoldsTests) => f.write_str("holds a running test"),
            Verdict::ResolvedAndWired(Wired::InvokedBy(by)) => write!(f, "invoked by {by}"),
            Verdict::ResolvedAndWired(Wired::ProvedOnItsCases(languages)) => {
                let names: Vec<&str> = languages.iter().map(Language::as_str).collect();
                write!(
                    f,
                    "proved on its cases in the controls pack ({}); whether a project installed it is not checked here",
                    names.join(", ")
                )
            }
            Verdict::ResolvedNotWired(NotWired::NoEvidence(language, gap)) => {
                write!(f, "in the controls pack ({language}): {gap}")
            }
            Verdict::ResolvedNotWired(NotWired::NotRegistered) => {
                f.write_str("the script exists and no hook in the settings file runs it")
            }
            Verdict::ResolvedNotWired(NotWired::NotATest(file)) => {
                write!(f, "defined in {file} with no test attribute")
            }
            Verdict::ResolvedNotWired(NotWired::Ignored(file)) => {
                write!(f, "#[ignore]d in {file}, so the default run skips it")
            }
            Verdict::ResolvedNotWired(NotWired::NoTests) => {
                f.write_str("the file holds no test the harness runs")
            }
            Verdict::ResolvedNotWired(NotWired::NotDeclared { module, parent }) => {
                write!(
                    f,
                    "it holds tests and no module declares it: no `mod {module};` in {parent}"
                )
            }
            Verdict::ResolvedNotWired(NotWired::NotInvoked { by, missing }) => {
                write!(f, "{by} does not reference {missing}")
            }
            Verdict::ResolvedNotWired(NotWired::InvokerAbsent(by)) => {
                write!(f, "the invoker {by} is not there")
            }
            Verdict::Missing => f.write_str("not found under the supplied root"),
            Verdict::Uncheckable(Uncheckable::RootNotSupplied(root)) => {
                write!(f, "no --root {root}=<path> was supplied")
            }
            Verdict::Uncheckable(Uncheckable::SettingsNotSupplied) => {
                f.write_str("the script exists; no --settings was supplied to say if it is wired")
            }
            Verdict::Uncheckable(Uncheckable::NoCrateRoot(file)) => write!(
                f,
                "no src/ or tests/ above {file}, so what must declare it cannot be told"
            ),
            Verdict::Unmapped => {
                f.write_str("neither the controls map nor the controls pack places it")
            }
            Verdict::Disagrees(why) => why.fmt(f),
        }
    }
}

/// One control occurrence and its verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<'a> {
    tag: &'a RuleTag,
    control: &'a Control,
    location: Option<&'a Location>,
    verdict: Verdict,
}

impl<'a> Row<'a> {
    /// The rule naming the control.
    #[must_use]
    pub fn tag(&self) -> &'a RuleTag {
        self.tag
    }

    /// The control, as the rule names it.
    #[must_use]
    pub fn control(&self) -> &'a Control {
        self.control
    }

    /// Where the map places it, if it does.
    #[must_use]
    pub fn location(&self) -> Option<&'a Location> {
        self.location
    }

    /// The verdict.
    #[must_use]
    pub fn verdict(&self) -> &Verdict {
        &self.verdict
    }
}

/// Whether a `[[proposed]]` entry still describes a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// The rule exists and does not name the control yet.
    Open,
    /// No rule in the corpus has this tag.
    NoSuchRule,
    /// The rule already names the control: the proposal was taken, and the
    /// entry belongs in `[[control]]`.
    Accepted,
}

impl fmt::Display for Standing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Standing::Open => "open",
            Standing::NoSuchRule => "no rule in the corpus has this tag",
            Standing::Accepted => {
                "the rule already names this control; move the entry to [[control]]"
            }
        })
    }
}

/// One `[[proposed]]` entry: the verdict its control would get, and whether the
/// proposal still stands. The verdict is reported and never graded; only a
/// proposal that no longer stands fails the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalRow<'a> {
    control: &'a ControlId,
    proposal: &'a Proposal,
    verdict: Verdict,
    standing: Standing,
}

impl<'a> ProposalRow<'a> {
    /// The rule the control is proposed for.
    #[must_use]
    pub fn tag(&self) -> &'a RuleTag {
        self.proposal.rule()
    }

    /// The control.
    #[must_use]
    pub fn control(&self) -> &'a ControlId {
        self.control
    }

    /// Where the map places it.
    #[must_use]
    pub fn location(&self) -> &'a Location {
        self.proposal.location()
    }

    /// The verdict it would get if the rule named it.
    #[must_use]
    pub fn verdict(&self) -> &Verdict {
        &self.verdict
    }

    /// Whether the proposal still stands.
    #[must_use]
    pub fn standing(&self) -> Standing {
        self.standing
    }

    /// Whether the proposal still stands. Exhaustive over [`Standing`].
    #[must_use]
    pub fn is_open(&self) -> bool {
        match self.standing {
            Standing::Open => true,
            Standing::NoSuchRule | Standing::Accepted => false,
        }
    }
}

/// Every verdict, every map entry no rule claims, and every proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution<'a> {
    rows: Vec<Row<'a>>,
    unclaimed: Vec<&'a ControlId>,
    proposals: Vec<ProposalRow<'a>>,
    pack_faults: Vec<PackFault<'a>>,
    pack_offers: usize,
}

impl<'a> Resolution<'a> {
    /// What is wrong with the controls pack itself, whatever any status says.
    #[must_use]
    pub fn pack_faults(&self) -> &[PackFault<'a>] {
        &self.pack_faults
    }

    /// How many rows of the pack hold a rule whose status does not name them:
    /// controls on offer. Counted and never graded, because naming one is a
    /// status change and the status is the operator's.
    #[must_use]
    pub fn pack_offers(&self) -> usize {
        self.pack_offers
    }

    /// One row per control occurrence, rules in tag order, controls in the
    /// order each rule writes them.
    #[must_use]
    pub fn rows(&self) -> &[Row<'a>] {
        &self.rows
    }

    /// Map entries no rule names — a placement for a control that no longer
    /// exists, which is a lying artefact in the map itself.
    #[must_use]
    pub fn unclaimed(&self) -> &[&'a ControlId] {
        &self.unclaimed
    }

    /// Every `[[proposed]]` entry, in map order.
    #[must_use]
    pub fn proposals(&self) -> &[ProposalRow<'a>] {
        &self.proposals
    }

    /// The run's outcome: `Fail` if anything definitely failed or the map is
    /// stale, else `Disarmed` if anything could not be checked, else `Pass`. A
    /// definite failure outranks "could not check", because reporting a
    /// missing hook as merely disarmed would hide the one fact that is known.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        let rows = self.rows.iter().map(|row| row.verdict.outcome());
        let stale = (!self.unclaimed.is_empty()).then_some(Outcome::Fail);
        // A proposal's verdict is never graded: the rule does not claim the
        // control, so nothing it says is false. One that no longer stands is.
        let lapsed = self
            .proposals
            .iter()
            .any(|p| !p.is_open())
            .then_some(Outcome::Fail);
        let faults = (!self.pack_faults.is_empty()).then_some(Outcome::Fail);
        rows.chain(stale)
            .chain(lapsed)
            .chain(faults)
            .max()
            .unwrap_or(Outcome::Pass)
    }
}

/// Resolve every control the library's rules name.
#[must_use]
pub fn resolve<'a>(
    library: &'a Library<Validated>,
    map: &'a ControlMap,
    snapshot: &'a Snapshot,
    settings: Option<&HookRegistry>,
) -> Resolution<'a> {
    let mut rules: Vec<_> = library.rules().iter().collect();
    rules.sort_by(|a, b| a.tag().as_str().cmp(b.tag().as_str()));

    let mut claimed = std::collections::BTreeSet::new();
    let mut rows = Vec::new();
    for rule in &rules {
        let Some(controls) = rule.status().named_controls() else {
            continue;
        };
        for control in controls.as_slice() {
            let id = ControlId::of(control);
            let location = map.locate(&id);
            let verdict = if control.kind().is_from_pack() {
                pack_verdict(rule, &id, map, snapshot)
            } else {
                verdict(location, snapshot, settings)
            };
            claimed.insert(id);
            rows.push(Row {
                tag: rule.tag(),
                control,
                location,
                verdict,
            });
        }
    }
    let unclaimed = map
        .entries()
        // A generated entry exists because a detector does; only a hand-written
        // one can go stale.
        .filter(|(_, location)| location.artefact().is_authored())
        .map(|(id, _)| id)
        .filter(|id| !claimed.contains(*id))
        .collect();
    let proposals = map
        .proposals()
        .map(|(id, proposal)| {
            let standing = match rules.iter().find(|r| r.tag() == proposal.rule()) {
                None => Standing::NoSuchRule,
                Some(rule) => match rule.status().named_controls() {
                    Some(named) if named.as_slice().iter().any(|c| ControlId::of(c) == *id) => {
                        Standing::Accepted
                    }
                    Some(_) | None => Standing::Open,
                },
            };
            ProposalRow {
                control: id,
                proposal,
                verdict: verdict(Some(proposal.location()), snapshot, settings),
                standing,
            }
        })
        .collect();
    let named = |tag: &RuleTag, id: &ControlId| {
        rows.iter()
            .any(|row| row.tag == tag && ControlId::of(row.control) == *id)
    };
    let pack_offers = snapshot
        .pack
        .rows()
        .filter(|(_, row)| !named(row.tag(), row.control()))
        .count();
    let pack_faults = pack_faults(&rules, map, snapshot);
    Resolution {
        rows,
        unclaimed,
        proposals,
        pack_faults,
        pack_offers,
    }
}

/// The verdict on a control from the pack: its row is there for this rule, its
/// cases are there, a gate runs them, and the table and the rule's status agree
/// about how much it holds.
fn pack_verdict(rule: &Rule, id: &ControlId, map: &ControlMap, snapshot: &Snapshot) -> Verdict {
    let rows = snapshot.pack.rows_for(rule.tag(), id);
    if rows.is_empty() {
        return Verdict::Unmapped;
    }
    for (language, row) in &rows {
        if let Some(gap) = row.gaps().first() {
            return Verdict::ResolvedNotWired(NotWired::NoEvidence(
                (*language).clone(), // allow:clone: the verdict outlives the snapshot borrow it reports on
                gap.clone(),         // allow:clone: as above
            ));
        }
    }
    if let Some(why) = pack::disagreement(rule.status(), rule.home(), &rows) {
        return Verdict::Disagrees(why);
    }
    match pack_run(map, snapshot) {
        Verdict::ResolvedAndWired(_) => Verdict::ResolvedAndWired(Wired::ProvedOnItsCases(
            rows.iter()
                .map(|(language, _)| (*language).clone()) // allow:clone: as above
                .collect(),
        )),
        not_run => not_run,
    }
}

/// Whether anything runs the pack: each invoker names the next, the last names
/// the runner, and the runner names each folder's own `run.sh`.
fn pack_run(map: &ControlMap, snapshot: &Snapshot) -> Verdict {
    let Some(place) = map.pack() else {
        return Verdict::Unmapped;
    };
    let look = |path: &RelPath| snapshot.at(map.here(), path);
    match look(place.runner()) {
        None => not_supplied(map.here()),
        Some(Found::File(text)) => {
            if scan::shell_invokes(&scan::shell_lines(text), CASE_RUNNER) {
                invoked(look, place.invoked_by(), place.runner().file_name())
            } else {
                Verdict::ResolvedNotWired(NotWired::NotInvoked {
                    by: place.runner().clone(), // allow:clone: the verdict owns the path it reports, outliving the map borrow
                    missing: CASE_RUNNER.to_owned(),
                })
            }
        }
        Some(Found::Absent | Found::Tree(_)) => Verdict::Missing,
    }
}

/// Every fault in the pack that no rule's status has to name for it to matter:
/// a control on offer with no evidence is offered as proved.
fn pack_faults<'a>(
    rules: &[&'a Rule],
    map: &ControlMap,
    snapshot: &'a Snapshot,
) -> Vec<PackFault<'a>> {
    let mut faults = Vec::new();
    for (language, row) in snapshot.pack.rows() {
        match rules
            .iter()
            .find(|r| r.tag() == row.tag())
            .map(|r| r.status().emittability())
        {
            Some(Emittability::Emit) => {}
            Some(Emittability::Suppress) => faults.push(PackFault::WithdrawnRule(language, row)),
            None => faults.push(PackFault::NoSuchRule(language, row)),
        }
        faults.extend(
            row.gaps()
                .iter()
                .map(|gap| PackFault::Incomplete(language, row, gap)),
        );
    }
    if !snapshot.pack.languages().is_empty() {
        match pack_run(map, snapshot) {
            Verdict::ResolvedAndWired(_) => {}
            not_run => faults.push(PackFault::NotRun(not_run)),
        }
    }
    faults
}

fn verdict(
    location: Option<&Location>,
    snapshot: &Snapshot,
    settings: Option<&HookRegistry>,
) -> Verdict {
    let Some(location) = location else {
        return Verdict::Unmapped;
    };
    let root = location.root();
    let look = |path: &RelPath| snapshot.at(root, path);
    match location.artefact() {
        Artefact::HookScript { file } => match look(file) {
            None => not_supplied(root),
            Some(Found::File(_)) => match settings {
                None => Verdict::Uncheckable(Uncheckable::SettingsNotSupplied),
                Some(registry) if registry.registers(file.file_name()) => {
                    Verdict::ResolvedAndWired(Wired::Registered)
                }
                Some(_) => Verdict::ResolvedNotWired(NotWired::NotRegistered),
            },
            Some(Found::Absent | Found::Tree(_)) => Verdict::Missing,
        },
        // Wired only at the path the pack installs to, so a hand-written
        // original of the same name, still registered mid-migration, is not
        // mistaken for the generated script it is waiting to be replaced by.
        Artefact::GeneratedHook { file, installed } => match look(file) {
            None => not_supplied(root),
            Some(Found::File(_)) => match settings {
                None => Verdict::Uncheckable(Uncheckable::SettingsNotSupplied),
                Some(registry) if registry.registers(installed) => {
                    Verdict::ResolvedAndWired(Wired::Registered)
                }
                Some(_) => Verdict::ResolvedNotWired(NotWired::NotRegistered),
            },
            Some(Found::Absent | Found::Tree(_)) => Verdict::Missing,
        },
        Artefact::TestFunction { within, function } => match look(within) {
            None => not_supplied(root),
            Some(Found::Absent) => Verdict::Missing,
            Some(Found::File(text)) => {
                test_function([(within.as_str(), text.as_str())], function.as_str())
            }
            Some(Found::Tree(files)) => test_function(
                files.iter().map(|(p, t)| (p.as_str(), t.as_str())),
                function.as_str(),
            ),
        },
        Artefact::TestFile { file, reach } => match look(file) {
            None => not_supplied(root),
            Some(Found::File(text)) => {
                if scan::has_running_test(&scan::RustCode::strip(text).lines()) {
                    reached(&look, file, reach)
                } else {
                    Verdict::ResolvedNotWired(NotWired::NoTests)
                }
            }
            Some(Found::Absent | Found::Tree(_)) => Verdict::Missing,
        },
        Artefact::GateScript { file, invoked_by } => match look(file) {
            None => not_supplied(root),
            Some(Found::File(_)) => invoked(look, invoked_by, file.file_name()),
            Some(Found::Absent | Found::Tree(_)) => Verdict::Missing,
        },
        Artefact::GateFunction {
            file,
            function,
            invoked_by,
        } => match look(file) {
            None => not_supplied(root),
            Some(Found::File(text))
                if scan::shell_fn(&scan::shell_lines(text), function.as_str()) =>
            {
                invoked(look, invoked_by, function.as_str())
            }
            Some(Found::File(_) | Found::Absent | Found::Tree(_)) => Verdict::Missing,
        },
    }
}

fn not_supplied(root: &RootName) -> Verdict {
    Verdict::Uncheckable(Uncheckable::RootNotSupplied(root.clone())) // allow:clone: the verdict outlives the borrow of the map it names
}

/// The verdict on a test function searched for across one or more files: the
/// strongest definition found wins, so a test duplicated as a helper elsewhere
/// does not hide the one the harness runs.
fn test_function<'t>(files: impl IntoIterator<Item = (&'t str, &'t str)>, name: &str) -> Verdict {
    let mut best: Option<(TestMark, &str)> = None;
    for (path, text) in files {
        let Some(mark) = scan::rust_fn(&scan::RustCode::strip(text).lines(), name) else {
            continue;
        };
        let rank = |m: TestMark| match m {
            TestMark::Runs => 2,
            TestMark::Ignored => 1,
            TestMark::NotATest => 0,
        };
        if best.is_none_or(|(b, _)| rank(mark) > rank(b)) {
            best = Some((mark, path));
        }
    }
    match best {
        None => Verdict::Missing,
        Some((TestMark::Runs, path)) => {
            Verdict::ResolvedAndWired(Wired::RunsAsTest(path.to_owned()))
        }
        Some((TestMark::Ignored, path)) => {
            Verdict::ResolvedNotWired(NotWired::Ignored(path.to_owned()))
        }
        Some((TestMark::NotATest, path)) => {
            Verdict::ResolvedNotWired(NotWired::NotATest(path.to_owned()))
        }
    }
}

/// The verdict on a test file that holds a running test: does the compiler
/// ever see it? Every level of its module path must be declared by one of its
/// parent's files, outermost first; the first level nobody declares decides.
fn reached<'f>(
    look: &impl Fn(&RelPath) -> Option<&'f Found>,
    file: &RelPath,
    reach: &Reach,
) -> Verdict {
    let levels = match reach {
        Reach::CrateRoot => return Verdict::ResolvedAndWired(Wired::HoldsTests),
        Reach::Unknown => {
            return Verdict::Uncheckable(Uncheckable::NoCrateRoot(file.clone())); // allow:clone: the verdict owns the path it reports, outliving the map borrow
        }
        Reach::Module(levels) => levels,
    };
    for level in levels {
        let declared = match level.parent() {
            ModuleParent::Files(files) => files.iter().any(|f| match look(f) {
                Some(Found::File(text)) => {
                    scan::declares_mod(&scan::RustCode::strip(text).lines(), level.name())
                }
                Some(Found::Absent | Found::Tree(_)) | None => false,
            }),
            ModuleParent::AnyCrateIn(dir) => match look(dir) {
                Some(Found::Tree(files)) => files.iter().any(|(path, text)| {
                    let top_level = path
                        .strip_prefix(dir.as_str())
                        .and_then(|rest| rest.strip_prefix('/'))
                        .is_some_and(|name| !name.contains('/'));
                    top_level
                        && scan::declares_mod(&scan::RustCode::strip(text).lines(), level.name())
                }),
                Some(Found::Absent | Found::File(_)) | None => false,
            },
        };
        if !declared {
            return Verdict::ResolvedNotWired(NotWired::NotDeclared {
                module: level.name().to_owned(),
                parent: level.parent().clone(), // allow:clone: the verdict owns where it looked, outliving the map borrow
            });
        }
    }
    Verdict::ResolvedAndWired(Wired::HoldsTests)
}

/// The verdict on a gate whose artefact exists: does each link of its invoker
/// chain reference the next, and the last reference the gate? The first link
/// that is absent or silent decides, and is the one named.
fn invoked<'f>(
    look: impl Fn(&RelPath) -> Option<&'f Found>,
    chain: &InvokerChain,
    token: &str,
) -> Verdict {
    let links: Vec<&RelPath> = chain.links().collect();
    for (i, link) in links.iter().enumerate() {
        let next = links.get(i + 1).map_or(token, |l| l.file_name());
        let owned = || (*link).clone(); // allow:clone: the verdict owns the path it reports, outliving the map borrow
        match look(link) {
            Some(Found::File(text)) if scan::shell_invokes(&scan::shell_lines(text), next) => {}
            Some(Found::File(_)) => {
                return Verdict::ResolvedNotWired(NotWired::NotInvoked {
                    by: owned(),
                    missing: next.to_owned(),
                });
            }
            Some(Found::Absent | Found::Tree(_)) | None => {
                return Verdict::ResolvedNotWired(NotWired::InvokerAbsent(owned()));
            }
        }
    }
    Verdict::ResolvedAndWired(Wired::InvokedBy(chain.clone())) // allow:clone: the verdict owns the chain it reports, outliving the map borrow
}
