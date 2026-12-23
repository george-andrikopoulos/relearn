//! The committed mapping from a control's name to the place it lives.
//!
//! A rule names its controls by kind and name — `hook:no-anyhow-in-lib`,
//! `test:the_catalogue_has_not_grown_without_a_migration_to_carry_it` — and
//! nothing in that text says *which repository* holds the artefact or *where in
//! it*. The rule format is deliberately left alone (ARCHITECTURE.md decisions
//! log, 2026-10-30): this file answers the question beside it, one entry per
//! control, so the answer is versioned, reviewable and checked against the
//! corpus in both directions.
//!
//! Parsed once, here, into types that cannot hold a malformed entry: a hook
//! with an invoker, a gate without one, a path that climbs out of its root.
//! Interior code never re-checks any of it (`[R:parse-dont-validate]`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;

use crate::emit::hooks::{HOOKS_DIR, INSTALL_DIR, PACK_DIR};
use crate::library::{Library, Validated};
use crate::rule::{Control, ControlError, ControlKind, Controls, RuleTag, RuleTagError};

/// Why a mapping file could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MapError {
    /// The file is not the TOML shape this module reads.
    #[error("the control map is not valid: {0}")]
    Toml(String),

    /// A root name outside `[a-z0-9][a-z0-9-]*`.
    #[error("root name `{0}` must match [a-z0-9][a-z0-9-]*")]
    RootName(String),

    /// A path that is empty, absolute, backslashed, or climbs with `..`.
    #[error("path `{value}` is not a relative path inside its root: {why}")]
    Path {
        /// The path as written.
        value: String,
        /// What is wrong with it.
        why: PathProblem,
    },

    /// A function name that is not an identifier.
    #[error("function `{0}` is not an identifier")]
    Function(String),

    /// An `invoked_by` list that is not a chain.
    #[error("{0}")]
    InvokerChain(ChainProblem),

    /// The `control` field does not parse as a control.
    #[error("control `{value}`: {source}")]
    Control {
        /// The text as written.
        value: String,
        /// Why it does not parse.
        #[source]
        source: ControlError,
    },

    /// The `control` field names more than one control, or carries a coverage
    /// note. A mapping entry is about one artefact; a note is about a rule.
    #[error("control `{0}` must be exactly one `kind:name`, with no `(coverage note)`")]
    NotOneControl(String),

    /// Two entries for one control — two answers to "where does it live?".
    /// A `[[proposed]]` entry counts: proposing a control already placed is a
    /// second answer too.
    #[error("control `{0}` is mapped twice")]
    Duplicate(String),

    /// A `[[proposed]]` entry whose `rule` is not a tag.
    #[error("proposed control `{control}`: `rule`: {source}")]
    ProposalRule {
        /// The control the proposal is for.
        control: String,
        /// Why the tag does not parse.
        #[source]
        source: RuleTagError,
    },

    /// A hook a rule's `[[detector]]` defines, also placed by hand. The
    /// detector is the hook's one home: delete the map entry.
    #[error(
        "control `{0}` is generated from a rule's detector and also placed in the map; delete the map entry"
    )]
    DetectorAlsoMapped(String),

    /// The fields given do not describe an artefact of this kind.
    #[error("control `{control}`: {why}")]
    Shape {
        /// The control as written.
        control: String,
        /// What the entry has that its kind does not take, or lacks.
        why: ShapeProblem,
    },
}

/// What is wrong with a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PathProblem {
    /// Nothing at all.
    #[error("it is empty")]
    Empty,
    /// Starts at a filesystem root or a drive.
    #[error("it is absolute")]
    Absolute,
    /// Uses `\`. The committed file is read on every OS, so it is written once,
    /// with `/`.
    #[error("it uses `\\`; write `/`")]
    Backslash,
    /// A `..` or empty segment — a path that can leave its root is a path into
    /// a repository nobody supplied.
    #[error("it has a `..` or empty segment")]
    Segment,
}

/// What an entry's fields fail to describe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ShapeProblem {
    /// A hook is a script, registered by a settings file; it has no function
    /// and no invoker.
    #[error("a hook takes `path` only — no `function`, no `invoked_by`")]
    HookTakesPathOnly,
    /// A test is run by the test harness, not by an invoker.
    #[error("a test takes no `invoked_by`; the test harness is what runs it")]
    TestTakesNoInvoker,
    /// A test named by file only must be a Rust file, the only kind whose
    /// tests this module can recognise.
    #[error("a test named by file must be a `.rs` file")]
    TestFileNotRust,
    /// A gate nothing invokes is a gate that never runs.
    #[error("a gate needs `invoked_by`: the file that runs it")]
    GateNeedsInvoker,
    /// A control from the controls pack has one home, its row there.
    #[error(
        "a control from the controls pack is placed by its row in `<pack>/<language>/controls.tsv`; delete this entry"
    )]
    PlacedByThePack,
}

/// The name of a root: a repository or directory the caller supplies with
/// `--root <name>=<path>`. The map says which root a control lives in; only
/// the command line says where that root is on this machine.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RootName(String);

impl RootName {
    /// Parse a root name: `[a-z0-9][a-z0-9-]*`, the same shape as a tag body.
    pub fn parse(s: impl Into<String>) -> Result<Self, MapError> {
        let s = s.into();
        let mut chars = s.chars();
        let head_ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let tail_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if head_ok && tail_ok {
            Ok(RootName(s))
        } else {
            Err(MapError::RootName(s))
        }
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RootName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A path relative to a root, forward-slash separated, that cannot leave it.
/// `.` is the root itself.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelPath(String);

impl RelPath {
    /// Parse a relative path.
    pub fn parse(s: impl Into<String>) -> Result<Self, MapError> {
        let s = s.into();
        let problem = if s.is_empty() {
            Some(PathProblem::Empty)
        } else if s.contains('\\') {
            Some(PathProblem::Backslash)
        } else if s.starts_with('/') || s.as_bytes().get(1) == Some(&b':') {
            Some(PathProblem::Absolute)
        } else if s != "." && s.split('/').any(|seg| seg.is_empty() || seg == "..") {
            Some(PathProblem::Segment)
        } else {
            None
        };
        match problem {
            Some(why) => Err(MapError::Path { value: s, why }),
            None => Ok(RelPath(s)),
        }
    }

    /// The path as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last segment — the file name a settings file or an invoker
    /// references.
    #[must_use]
    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    /// Whether this names the root itself.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.0 == "."
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The files that run a gate, entry point first. Each references the next and
/// the last references the gate, so a gate reached through `pre-push` →
/// `check.sh` is checked at both links rather than at the last one alone
/// (TODO, 2026-10-30: "a gate's wiring is one link deep"). Non-empty, with no
/// file twice, by construction.
///
/// The entry point itself is still a claim: that git runs `.githooks/pre-push`
/// depends on `core.hooksPath`, which lives in each clone's config and in no
/// file a snapshot can read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvokerChain {
    entry: RelPath,
    rest: Vec<RelPath>,
}

impl InvokerChain {
    fn parse(links: Vec<String>) -> Result<Self, MapError> {
        let mut parsed = links
            .into_iter()
            .map(RelPath::parse)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter();
        let entry = parsed
            .next()
            .ok_or(MapError::InvokerChain(ChainProblem::Empty))?;
        let rest: Vec<RelPath> = parsed.collect();
        let mut seen = BTreeSet::new();
        for link in std::iter::once(&entry).chain(&rest) {
            if !seen.insert(link.as_str()) {
                return Err(MapError::InvokerChain(ChainProblem::Repeated(
                    link.as_str().to_owned(),
                )));
            }
        }
        Ok(InvokerChain { entry, rest })
    }

    /// Every link, entry point first.
    pub fn links(&self) -> impl Iterator<Item = &RelPath> {
        std::iter::once(&self.entry).chain(&self.rest)
    }
}

impl fmt::Display for InvokerChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for link in self.links() {
            if !first {
                f.write_str(" -> ")?;
            }
            first = false;
            write!(f, "{link}")?;
        }
        Ok(())
    }
}

/// Why an `invoked_by` list does not describe a chain.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChainProblem {
    /// `invoked_by = []`: a gate nothing invokes.
    #[error("`invoked_by` is an empty list; name the file that runs the gate")]
    Empty,
    /// A file named twice would be a loop, and proves nothing the first
    /// mention did not.
    #[error("`invoked_by` names {0:?} twice")]
    Repeated(String),
}

/// Where the compiler learns a test file exists, read from its path once, at
/// parse (TODO, 2026-10-30: a file holding `#[test]` was read as wired
/// whether or not any module declared it, and an undeclared file is never
/// compiled).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// Cargo builds it as a crate of its own: a file directly under `tests/`,
    /// `examples/` or `benches/`, a crate root (`src/lib.rs`, `src/main.rs`),
    /// or a binary under `src/bin/`.
    CrateRoot,
    /// A module of a crate: every level, outermost first, must be declared by
    /// its parent.
    Module(Vec<ModuleLevel>),
    /// No `src/` or `tests/` directory above it, so where its crate starts
    /// cannot be told from the path. Read as UNCHECKABLE, never as wired.
    Unknown,
}

/// One level of a module path: the name, and where its `mod <name>;` may be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleLevel {
    name: String,
    parent: ModuleParent,
}

impl ModuleLevel {
    /// The module's name, as `mod <name>;` declares it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the declaration may be.
    #[must_use]
    pub fn parent(&self) -> &ModuleParent {
        &self.parent
    }
}

/// Where a module's declaration may be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleParent {
    /// Any one of these files: `<dir>.rs` or `<dir>/mod.rs`, or a crate's
    /// `lib.rs` or `main.rs`.
    Files(Vec<RelPath>),
    /// Any file directly inside this `tests/` directory, each a crate root of
    /// its own; read as a tree.
    AnyCrateIn(RelPath),
}

impl fmt::Display for ModuleParent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModuleParent::Files(files) => {
                let names: Vec<&str> = files.iter().map(RelPath::as_str).collect();
                f.write_str(&names.join(" or "))
            }
            ModuleParent::AnyCrateIn(dir) => write!(f, "any file directly in {dir}/"),
        }
    }
}

impl Reach {
    /// Read a test file's path. The file is a validated `.rs` [`RelPath`], so
    /// every path built here is one too.
    fn of(file: &RelPath) -> Self {
        let segments: Vec<&str> = file.as_str().split('/').collect();
        let Some((leaf, dirs)) = segments.split_last() else {
            return Reach::Unknown;
        };
        let stem = leaf.strip_suffix(".rs").unwrap_or(leaf);
        if dirs
            .last()
            .is_some_and(|d| matches!(*d, "tests" | "examples" | "benches"))
        {
            return Reach::CrateRoot;
        }
        let Some(k) = dirs.iter().rposition(|d| *d == "src" || *d == "tests") else {
            return Reach::Unknown;
        };
        let base = dirs[..=k].join("/");
        let in_src = dirs[k] == "src";
        let mut names: Vec<&str> = dirs[k + 1..].to_vec();
        if stem != "mod" {
            names.push(stem);
        }
        let crate_root = match names.as_slice() {
            [] => return Reach::Unknown,
            ["lib" | "main"] => in_src && dirs.len() == k + 1,
            ["bin", _] | ["bin", _, "main"] => in_src,
            _ => false,
        };
        if crate_root {
            return Reach::CrateRoot;
        }
        let levels = (0..names.len())
            .map(|i| {
                let parent = match (i, in_src) {
                    (0, true) => ModuleParent::Files(vec![
                        RelPath(format!("{base}/lib.rs")),
                        RelPath(format!("{base}/main.rs")),
                    ]),
                    (0, false) => ModuleParent::AnyCrateIn(RelPath(base.clone())), // allow:clone: each level owns the base path it names
                    _ => {
                        let dir = format!("{base}/{}", names[..i].join("/"));
                        ModuleParent::Files(vec![
                            RelPath(format!("{dir}.rs")),
                            RelPath(format!("{dir}/mod.rs")),
                        ])
                    }
                };
                ModuleLevel {
                    name: names[i].to_owned(),
                    parent,
                }
            })
            .collect();
        Reach::Module(levels)
    }

    /// Every path the reach needs read.
    fn reads(&self) -> Vec<&RelPath> {
        match self {
            Reach::CrateRoot | Reach::Unknown => Vec::new(),
            Reach::Module(levels) => levels
                .iter()
                .flat_map(|l| match &l.parent {
                    ModuleParent::Files(files) => files.iter().collect::<Vec<_>>(),
                    ModuleParent::AnyCrateIn(dir) => vec![dir],
                })
                .collect(),
        }
    }
}

/// `invoked_by` as written: one file, or a chain, entry point first.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawInvokers {
    One(String),
    Chain(Vec<String>),
}

impl RawInvokers {
    fn into_chain(self) -> Result<InvokerChain, MapError> {
        match self {
            RawInvokers::One(link) => InvokerChain::parse(vec![link]),
            RawInvokers::Chain(links) => InvokerChain::parse(links),
        }
    }
}

/// A function name: `[A-Za-z_][A-Za-z0-9_]*`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident(String);

impl Ident {
    /// Parse an identifier.
    pub fn parse(s: impl Into<String>) -> Result<Self, MapError> {
        let s = s.into();
        let mut chars = s.chars();
        let head_ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
        if head_ok && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
            Ok(Ident(s))
        } else {
            Err(MapError::Function(s))
        }
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A control's identity: its kind and its name, without the coverage note. Two
/// rules naming one hook with different notes name one artefact.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ControlId {
    kind: ControlKind,
    name: String,
}

impl ControlId {
    /// The identity of a control a rule names.
    #[must_use]
    pub fn of(control: &Control) -> Self {
        ControlId {
            kind: control.kind(),
            name: control.name().to_owned(),
        }
    }

    /// Parse a mapping entry's `control` field: exactly one control, no note.
    pub(super) fn parse(s: &str) -> Result<Self, MapError> {
        let controls = Controls::parse(s).map_err(|source| MapError::Control {
            value: s.to_owned(),
            source,
        })?;
        match controls.as_slice() {
            [only] if only.covers().is_none() => Ok(ControlId::of(only)),
            _ => Err(MapError::NotOneControl(s.to_owned())),
        }
    }

    /// The kind of control.
    #[must_use]
    pub fn kind(&self) -> ControlKind {
        self.kind
    }

    /// The control's name, without its kind prefix.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for ControlId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.kind.prefix(), self.name)
    }
}

/// What a control is, as a thing on disk — and therefore what "exists" and
/// "wired" mean for it. One variant per shape, so an entry that does not
/// describe one of them cannot be held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Artefact {
    /// A hook compiled from a rule's `[[detector]]` by `emit::hooks`: the
    /// script in this repository's pack, wired when the settings register it
    /// at the path the pack's README installs it to. Never written in the map;
    /// [`ControlMap::with_detectors`] adds it.
    GeneratedHook { file: RelPath, installed: String },
    /// A hook script. Exists: the file. Wired: a settings file registers it.
    HookScript {
        /// The script.
        file: RelPath,
    },
    /// A test function, searched for under a file or a directory. Exists:
    /// `fn <name>` is defined there. Wired: it carries `#[test]` and no
    /// `#[ignore]`, so the test harness runs it.
    TestFunction {
        /// A `.rs` file, a directory, or `.` for the whole root.
        within: RelPath,
        /// The function.
        function: Ident,
    },
    /// A Rust test file named as a whole. Exists: the file. Wired: it holds at
    /// least one `#[test]`.
    TestFile {
        /// The file.
        file: RelPath,
        /// Where the compiler learns it exists.
        reach: Reach,
    },
    /// A gate script. Exists: the file. Wired: the invoker references it.
    GateScript {
        /// The script.
        file: RelPath,
        /// The files that run it, entry point first.
        invoked_by: InvokerChain,
    },
    /// A function inside a gate script. Exists: the shell function is defined
    /// in the file. Wired: the invoker calls it on a line that is not its
    /// definition.
    GateFunction {
        /// The script defining the function.
        file: RelPath,
        /// The function.
        function: Ident,
        /// The files that run it, entry point first; the last calls it.
        invoked_by: InvokerChain,
    },
}

impl Artefact {
    /// The path that *is* the artefact — the script, the test file, or where
    /// a test function is searched for.
    #[must_use]
    pub fn primary(&self) -> &RelPath {
        match self {
            Artefact::HookScript { file }
            | Artefact::GeneratedHook { file, .. }
            | Artefact::TestFile { file, .. }
            | Artefact::GateScript { file, .. }
            | Artefact::GateFunction { file, .. } => file,
            Artefact::TestFunction { within, .. } => within,
        }
    }

    /// Every path resolution needs to read, under this artefact's root.
    #[must_use]
    pub fn reads(&self) -> Vec<&RelPath> {
        match self {
            Artefact::HookScript { file } | Artefact::GeneratedHook { file, .. } => vec![file],
            Artefact::TestFile { file, reach } => {
                std::iter::once(file).chain(reach.reads()).collect()
            }
            Artefact::TestFunction { within, .. } => vec![within],
            Artefact::GateScript { file, invoked_by }
            | Artefact::GateFunction {
                file, invoked_by, ..
            } => std::iter::once(file).chain(invoked_by.links()).collect(),
        }
    }

    /// Whether a person wrote this entry in `controls.toml`. Only an authored
    /// entry can be stale: a generated one exists because a detector does.
    #[must_use]
    pub fn is_authored(&self) -> bool {
        match self {
            Artefact::GeneratedHook { .. } => false,
            Artefact::HookScript { .. }
            | Artefact::TestFunction { .. }
            | Artefact::TestFile { .. }
            | Artefact::GateScript { .. }
            | Artefact::GateFunction { .. } => true,
        }
    }

    /// Build the artefact a kind and a set of fields describe — an exhaustive
    /// decision over the kind, so a new kind cannot compile until it says what
    /// it looks like on disk.
    fn build(
        kind: ControlKind,
        path: RelPath,
        function: Option<Ident>,
        invoked_by: Option<InvokerChain>,
    ) -> Result<Self, ShapeProblem> {
        match kind {
            ControlKind::Hook => match (function, invoked_by) {
                (None, None) => Ok(Artefact::HookScript { file: path }),
                _ => Err(ShapeProblem::HookTakesPathOnly),
            },
            ControlKind::UnitTest | ControlKind::PropertyTest => match (function, invoked_by) {
                (_, Some(_)) => Err(ShapeProblem::TestTakesNoInvoker),
                (Some(function), None) => Ok(Artefact::TestFunction {
                    within: path,
                    function,
                }),
                (None, None) if path.as_str().ends_with(".rs") => Ok(Artefact::TestFile {
                    reach: Reach::of(&path),
                    file: path,
                }),
                (None, None) => Err(ShapeProblem::TestFileNotRust),
            },
            ControlKind::Gate => match (function, invoked_by) {
                (_, None) => Err(ShapeProblem::GateNeedsInvoker),
                (None, Some(invoked_by)) => Ok(Artefact::GateScript {
                    file: path,
                    invoked_by,
                }),
                (Some(function), Some(invoked_by)) => Ok(Artefact::GateFunction {
                    file: path,
                    function,
                    invoked_by,
                }),
            },
            ControlKind::Pack(_) => Err(ShapeProblem::PlacedByThePack),
        }
    }
}

/// Where one control lives: a root, and the artefact under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    root: RootName,
    artefact: Artefact,
}

impl Location {
    /// The root the artefact lives under.
    #[must_use]
    pub fn root(&self) -> &RootName {
        &self.root
    }

    /// The artefact.
    #[must_use]
    pub fn artefact(&self) -> &Artefact {
        &self.artefact
    }
}

/// A control that already exists, placed for a rule that does not name it
/// yet: `[[proposed]]` in the map. Resolved and reported, never graded,
/// because naming it is a status change and the status is the operator's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    rule: RuleTag,
    location: Location,
}

impl Proposal {
    /// The rule the control is proposed for.
    #[must_use]
    pub fn rule(&self) -> &RuleTag {
        &self.rule
    }

    /// Where the control lives.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }
}

/// Where the controls pack is and what runs it: `[pack]` in the map. Always in
/// the map's own repository. Which controls it holds is the pack's own fact, in
/// each language's `controls.tsv`, and is not repeated here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackPlace {
    dir: RelPath,
    runner: RelPath,
    invoked_by: InvokerChain,
}

impl PackPlace {
    /// The pack's directory.
    #[must_use]
    pub fn dir(&self) -> &RelPath {
        &self.dir
    }

    /// The script that runs every language's cases.
    #[must_use]
    pub fn runner(&self) -> &RelPath {
        &self.runner
    }

    /// The files that run the runner, entry point first.
    #[must_use]
    pub fn invoked_by(&self) -> &InvokerChain {
        &self.invoked_by
    }

    fn reads(&self) -> impl Iterator<Item = &RelPath> {
        std::iter::once(&self.runner).chain(self.invoked_by.links())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPack {
    path: String,
    runner: String,
    invoked_by: RawInvokers,
}

impl RawPack {
    fn into_place(self) -> Result<PackPlace, MapError> {
        Ok(PackPlace {
            dir: RelPath::parse(self.path)?,
            runner: RelPath::parse(self.runner)?,
            invoked_by: self.invoked_by.into_chain()?,
        })
    }
}

/// The committed answer to "where does each control live?".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlMap {
    here: RootName,
    pack: Option<PackPlace>,
    entries: BTreeMap<ControlId, Location>,
    proposals: BTreeMap<ControlId, Proposal>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMap {
    here: String,
    pack: Option<RawPack>,
    #[serde(default)]
    control: Vec<RawEntry>,
    #[serde(default)]
    proposed: Vec<RawProposal>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProposal {
    rule: String,
    control: String,
    root: String,
    path: String,
    function: Option<String>,
    invoked_by: Option<RawInvokers>,
}

impl RawProposal {
    fn split(self) -> (String, RawEntry) {
        (
            self.rule,
            RawEntry {
                control: self.control,
                root: self.root,
                path: self.path,
                function: self.function,
                invoked_by: self.invoked_by,
            },
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    control: String,
    root: String,
    path: String,
    function: Option<String>,
    invoked_by: Option<RawInvokers>,
}

impl RawEntry {
    /// The entry's identity, its `control` text for an error, and its place.
    fn into_location(self) -> Result<(ControlId, String, Location), MapError> {
        let id = ControlId::parse(&self.control)?;
        let location = Location {
            root: RootName::parse(self.root)?,
            artefact: Artefact::build(
                id.kind(),
                RelPath::parse(self.path)?,
                self.function.map(Ident::parse).transpose()?,
                self.invoked_by.map(RawInvokers::into_chain).transpose()?,
            )
            .map_err(|why| MapError::Shape {
                control: self.control.clone(), // allow:clone: the error outlives the entry it names, which is consumed field by field above
                why,
            })?,
        };
        Ok((id, self.control, location))
    }
}

impl ControlMap {
    /// Parse a mapping file. All-or-nothing: one bad entry refuses the file,
    /// because a half-read map reports the controls it dropped as `UNMAPPED`
    /// and the reader would go and map them a second time.
    pub fn parse(text: &str) -> Result<Self, MapError> {
        let raw: RawMap = toml::from_str(text).map_err(|e| MapError::Toml(e.to_string()))?;
        let here = RootName::parse(raw.here)?;
        let pack = raw.pack.map(RawPack::into_place).transpose()?;
        let mut entries = BTreeMap::new();
        for entry in raw.control {
            let (id, control, location) = entry.into_location()?;
            if entries.contains_key(&id) {
                return Err(MapError::Duplicate(control));
            }
            entries.insert(id, location);
        }
        let mut proposals = BTreeMap::new();
        for raw in raw.proposed {
            let (rule, entry) = raw.split();
            let rule = RuleTag::parse(rule).map_err(|source| MapError::ProposalRule {
                control: entry.control.clone(), // allow:clone: owned by the error on the failure path only
                source,
            })?;
            let (id, control, location) = entry.into_location()?;
            if entries.contains_key(&id) || proposals.contains_key(&id) {
                return Err(MapError::Duplicate(control));
            }
            proposals.insert(id, Proposal { rule, location });
        }
        Ok(ControlMap {
            here,
            pack,
            entries,
            proposals,
        })
    }

    /// Every `[[proposed]]` entry, in a stable order.
    pub fn proposals(&self) -> impl Iterator<Item = (&ControlId, &Proposal)> {
        self.proposals.iter()
    }

    /// The root this map file sits in. The caller locates it from the map
    /// file's own path, so it never has to be supplied.
    #[must_use]
    pub fn here(&self) -> &RootName {
        &self.here
    }

    /// Where the controls pack is, if the map has one.
    #[must_use]
    pub fn pack(&self) -> Option<&PackPlace> {
        self.pack.as_ref()
    }

    /// Where a control lives, if the map says.
    #[must_use]
    pub fn locate(&self, id: &ControlId) -> Option<&Location> {
        self.entries.get(id)
    }

    /// Every mapped control, in a stable order.
    pub fn entries(&self) -> impl Iterator<Item = (&ControlId, &Location)> {
        self.entries.iter()
    }

    /// Every root any entry names, plus `here`.
    #[must_use]
    pub fn roots(&self) -> BTreeSet<&RootName> {
        let mut roots: BTreeSet<&RootName> = self
            .entries
            .values()
            .chain(self.proposals.values().map(Proposal::location))
            .map(Location::root)
            .collect();
        roots.insert(&self.here);
        roots
    }

    /// Every `(root, path)` resolution reads, deduplicated.
    #[must_use]
    pub fn reads(&self) -> BTreeSet<(&RootName, &RelPath)> {
        self.entries
            .values()
            .chain(self.proposals.values().map(Proposal::location))
            .flat_map(|loc| loc.artefact.reads().into_iter().map(|p| (&loc.root, p)))
            .chain(
                self.pack
                    .iter()
                    .flat_map(PackPlace::reads)
                    .map(|p| (&self.here, p)),
            )
            .collect()
    }

    /// This map plus one entry per write-time `[[detector]]` in the corpus,
    /// each locating `hook:<name>` at the generated script in this repository's
    /// pack. A commit-only detector has no hook script, so it locates nothing
    /// here.
    ///
    /// A detector is the hook's one home (`[R:one-home-per-rule]`), so a map
    /// entry for the same control is refused rather than preferred: two
    /// answers to "where does it live?" is the defect, whichever is right.
    ///
    /// # Errors
    /// [`MapError::DetectorAlsoMapped`] naming the first such control.
    pub fn with_detectors(mut self, library: &Library<Validated>) -> Result<Self, MapError> {
        for rule in library.rules() {
            for detector in rule.detectors() {
                if !detector.has_hook_script() {
                    continue;
                }
                let name = detector.name().as_str();
                let control = format!("hook:{name}");
                let id = ControlId::parse(&control)?;
                if self.entries.contains_key(&id) || self.proposals.contains_key(&id) {
                    return Err(MapError::DetectorAlsoMapped(control));
                }
                let file = RelPath::parse(format!("{PACK_DIR}/{HOOKS_DIR}/{name}.sh"))?;
                self.entries.insert(
                    id,
                    Location {
                        root: self.here.clone(), // allow:clone: every generated entry lives in this repository, and the map keeps owning its own name
                        artefact: Artefact::GeneratedHook {
                            file,
                            installed: format!("{INSTALL_DIR}/{name}.sh"),
                        },
                    },
                );
            }
        }
        Ok(self)
    }
}
