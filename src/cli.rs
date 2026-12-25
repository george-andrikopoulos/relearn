//! `cli` — argument parsing (`clap`, derive), command dispatch, and
//! human-readable diagnostics. Commands (TODO.md Phase A): `check` (validate,
//! write nothing), `build --targets <list>` (emit named targets; an unknown
//! target is a `clap` parse error, so it is rejected before any write), `list
//! --home <slug>` (rules filtered by home layer).
//!
//! `build` and `verify` also take `--home <slug>`, restricting the emission to
//! one home layer. It exists for emitting into a **user** scope, where the
//! domain layer is wanted and the project layer is not: project homes are
//! always-resident, so a project layer written to a user scope would load
//! unscoped in every session in every repository. Unlike `list --home`, a slug
//! no rule is in is an **error** — an empty emission would make the paired
//! `verify --home` pass over nothing.
//!
//! `--scope <audience>` narrows the same three commands by *audience* rather
//! than by owner, and is repeatable. The two questions are independent and so
//! are the flags: `--home` asks who maintains a rule, `--scope` asks who loads
//! it. **A rule declaring no `applies_to` is emitted under every audience**, so
//! adding a scope to one rule can never remove a different rule from an
//! existing build; only a scoped rule can be withheld, and only from an
//! audience it does not name. An audience no rule declares is an error for
//! `build` and `verify` — the emission would otherwise be quietly missing every
//! scoped rule while looking like a success — and merely an empty listing for
//! `list`, exactly as `--home` is.
//!
//! **Must NOT:** contain business logic. It translates arguments into calls on
//! `library`/`emit`/`fsio` and formats their results; the rules of the domain
//! live in those modules. Library code returns typed errors ([`CliError`] wraps
//! them); this module turns them into a process exit and a diagnostic.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use crate::aggregate::{Aggregate, AggregateError};
use crate::contribute::{self, Contribution, NotContributable, NotSuperseding, SupersedingVersion};
use crate::emit::claude_rules::{RulesForm, RulesLayer};
use crate::emit::{self, HomeSlug, OutputFile};
use crate::fsio::{self, ControlReadError, LoadError, RuleWriteError, VerifyError, WriteError};
use crate::library::{Library, Validated, ValidationError};
use crate::lint;
use crate::poke::{self, BroadcastCap, Reach, Trigger, UnknownTrigger};
use crate::pull::{Plan, Prune};
use crate::report::{InstallId, InstallIdError, K_ANONYMITY_FLOOR, Month, MonthError, Report};
use crate::resolve::{self, ControlMap, MapError, Outcome, RootName};
use crate::rule::{
    AdoptError, Approval, Approver, Authority, Body, CachedIsNotEditable, ControlRef, Date,
    DateError, EditableRule, EmptyText, ErrorClass, Home, Incident, NotPullable, Origin,
    OriginError, PulledRule, Recurrence, Rule, RuleTag, RuleTagError, ScopeTag, ScopeTagError,
    SourceArtefact, SourceId, Status, Title, Unwanted, Version, to_document,
};
use crate::scrub::{ScrubError, TermList};

#[macro_use]
mod out;

mod budget;
mod installed;
mod loads;
mod probe;

pub use budget::BudgetCliError;
pub use installed::InstalledCliError;
pub use loads::LoadsCliError;
pub use probe::ProbeCliError;

/// The `relearn` command line.
#[derive(Debug, Parser)]
#[command(
    name = "relearn",
    version,
    about = "Compile correction-derived rules from one neutral source to every AI assistant's instruction layer"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The subcommands.
///
/// `large_enum_variant` is allowed here, with its reason, rather than answered
/// by boxing fields. The lint's cost model is about an enum held in quantity or
/// passed in a loop, where the largest variant sets the size of every instance.
/// This one is constructed **once per process** by `clap` from `argv` and
/// destructured immediately; the entire cost is a few hundred bytes of stack in
/// `main`, once. Boxing `Option<PathBuf>` fields to satisfy it would add an
/// allocation and a layer of indirection to buy nothing measurable, which is the
/// shape `[R:measure-cost-per-task]` exists to refuse — and an unexamined lint
/// obeyed is as much an unverified claim as an unexamined lint suppressed.
#[allow(clippy::large_enum_variant, reason = "built once per process")]
#[derive(Debug, Subcommand)]
enum Command {
    /// Validate the rule library and write nothing; non-zero exit on any failure.
    Check {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
    },
    /// Compile the rule library to the selected targets.
    Build {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Output root the emitted files are written under.
        #[arg(long, default_value = ".")]
        out: PathBuf,
        /// Comma-separated targets to emit; an unknown target is rejected here,
        /// before any file is written. Defaults to every implemented target.
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "claude,cursor,copilot,agents,claude-rules"
        )]
        targets: Vec<Target>,
        /// Only emit rules homed in this layer (its slug: `global`, `domain-<name>`,
        /// `project-<slug>`). A slug no rule is in is an error, not an empty emission.
        #[arg(long)]
        home: Option<String>,
        /// Narrow to one audience; repeatable (`--scope rust --scope java`).
        /// A rule declaring no `applies_to` is emitted whatever is asked for;
        /// only a scoped rule can be withheld, and only from an audience it does
        /// not name. A scope no rule declares is an error, not a quiet drop.
        #[arg(long)]
        scope: Vec<String>,
        /// Which rules layer the `claude-rules` target writes: `user` (every
        /// domain home — for `~/.claude/rules/` or a pack) or `project=<name>`
        /// (that project's home and nothing else). Defaults to the project named
        /// by the `--out` directory, so a repository's bare build writes its
        /// own layer and never another project's.
        #[arg(long)]
        rules_layer: Option<String>,
        /// How much of each rule the `claude-rules` target writes: `full` (the
        /// default) or `digest`, each house-form rule as its actions and its
        /// check, with the example and the reasons left to the home's skill.
        #[arg(long)]
        rules_form: Option<String>,
    },
    /// List rules, optionally filtered by home layer (its slug).
    List {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Only rules whose home slug equals this (`global`, `domain-<name>`,
        /// `project-<slug>`).
        #[arg(long)]
        home: Option<String>,
        /// Only rules served by this audience; repeatable. Unlike `build` and
        /// `verify`, a scope no rule declares simply prints nothing — printing
        /// nothing *is* an answer here, as it is for `list --home`.
        #[arg(long)]
        scope: Vec<String>,
        /// How to print. `lines` is for a person; `tsv` is for a program that
        /// needs the corpus as data rather than re-deriving it from the files.
        #[arg(long, value_enum, default_value_t = ListFormat::Lines)]
        format: ListFormat,
    },
    /// Author a new rule file from its fields, refusing to overwrite an
    /// existing one.
    ///
    /// **This is a scaffold for the front matter, never a substitute for
    /// writing the rule.** The body and the incident are the rule; what this
    /// removes is the part that is mechanical and easy to get subtly wrong —
    /// eight required keys, a date that must parse, a home that must be
    /// well-formed, and the two payload rules (`source` only on a codified
    /// rule, `approval` only on a mandate) that are a parse error rather than
    /// a warning. Getting those wrong is how an authoring session ends in a
    /// diagnostic instead of a rule.
    ///
    /// The status is always `active` and is not an argument: a rule that is
    /// graduated or atticked on the day it is written is not a rule anyone
    /// learned anything from. `published_incident` is also absent, because it
    /// is authored when a rule is contributed and not before — and a rule file
    /// is hand-editable by design, so adding it later is the ordinary path
    /// rather than a gap.
    New {
        /// Directory of `*.md` rule files — where the new rule lands.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// The rule's tag, e.g. `R:no-allocation-on-the-hot-path`.
        #[arg(long)]
        tag: String,
        /// The one-line practice, imperative, as it will head every emitted
        /// format.
        #[arg(long)]
        title: String,
        /// What goes wrong without this rule, and the observable harm. The
        /// field that individuates a rule: if it cannot be stated, the material
        /// is reference knowledge rather than a rule.
        #[arg(long = "error-class")]
        error_class: String,
        /// The one home that owns this rule: `global`, `domain=<name>`,
        /// `org=<name>` or `project=<path>`.
        ///
        /// **Deliberately not the slug that `list --home` takes.** A slug is a
        /// filesystem-safe *identity* with no inverse — `HomeSlug` turns a
        /// project path's separators into dashes, so `project-c-repo-sub` names
        /// a home it cannot reconstruct. A slug can select an existing home; it
        /// cannot construct one, and a parser that pretended otherwise would
        /// silently invent a different project path.
        #[arg(long)]
        home: String,
        /// The date the rule was written, `YYYY-MM-DD`. Given, never read from
        /// a clock — the same invariant as `adopt --on`.
        #[arg(long)]
        on: String,
        /// `mined` (a real failure sits behind it), `codified` (standing
        /// practice written down) or `mandated` (a control framework requires
        /// it, and `--approved-by`/`--approval-control`/`--approved-on` are
        /// then required).
        #[arg(long, default_value = "mined")]
        origin: String,
        /// The artefact a **codified** rule was written down from. A parse
        /// error on any other origin, never a dropped field.
        #[arg(long)]
        source: Option<String>,
        /// Who signed off a mandated rule.
        #[arg(long = "approved-by")]
        approved_by: Option<String>,
        /// The control-framework reference a mandate implements.
        #[arg(long = "approval-control")]
        approval_control: Option<String>,
        /// The date a mandate was approved, `YYYY-MM-DD`.
        #[arg(long = "approved-on")]
        approved_on: Option<String>,
        /// The provenance prose: the dated incident, or the codification note.
        #[arg(long, conflicts_with = "incident_file")]
        incident: Option<String>,
        /// The provenance prose, read from a file — the usual choice, because
        /// it is a paragraph and a shell is a poor editor for one.
        #[arg(long = "incident-file", conflicts_with = "incident")]
        incident_file: Option<PathBuf>,
        /// The rule body, in markdown.
        #[arg(long, conflicts_with = "body_file")]
        body: Option<String>,
        /// The rule body, read from a file.
        #[arg(long = "body-file", conflicts_with = "body")]
        body_file: Option<PathBuf>,
        /// An audience this rule serves; repeatable. A rule declaring none is
        /// emitted under every audience.
        #[arg(long)]
        scope: Vec<String>,
        /// Render the rule document to stdout and write nothing.
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// Take a deliberate fork of a cached rule: it becomes editable and records
    /// what it was forked from, at which upstream version, and when.
    ///
    /// One of the two commands that write a rule file — this one rewrites an
    /// existing rule's authority, `new` creates one. Editing a cache in place
    /// is a silent fork; this is the loud one.
    Adopt {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// The rule to adopt, e.g. `R:verify-through-production-path`.
        #[arg(long)]
        tag: String,
        /// The date of the adoption, `YYYY-MM-DD`.
        ///
        /// **Given, never read from a clock.** The tool consults no ambient
        /// state — the same invariant that keeps a config file out — and a
        /// clock is ambient state that would also make this command
        /// untestable and its output unreproducible. `tests/solo_mode.rs`
        /// holds it.
        #[arg(long)]
        on: String,
    },
    /// Take a copy of an upstream rule into this install, as a cache.
    ///
    /// **The receiving half of `contribute`, and the only thing that creates a
    /// cache.** A cached rule compiles into your instruction layer exactly like
    /// one of your own — it keeps the home it arrived with — but it is not
    /// yours to edit: the write path refuses that, and `adopt` is how you take
    /// a deliberate fork instead.
    ///
    /// Nothing is fetched and nothing is synced. `--upstream` is a path on a
    /// drive both installs can see, given here like every other input, and a
    /// rule arrives because you asked for it by tag.
    Pull {
        /// Directory of `*.md` rule files — where the cache will land.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Path to the shared corpus: a directory holding `rules/*.md`.
        #[arg(long)]
        upstream: PathBuf,
        /// The rule to take a copy of, e.g. `R:parse-dont-validate`. Omit it
        /// and pass `--all` to work over the whole shared corpus instead.
        #[arg(long)]
        tag: Option<String>,
        /// Work over every rule on the drive rather than one named tag: take
        /// what this install does not hold, refresh what is behind, and report
        /// everything left alone with the reason.
        ///
        /// **Still asking, not syncing.** Nothing runs on a schedule and
        /// nothing decides on its own that a rule has become relevant — this is
        /// a person naming a whole corpus instead of one tag, and it still
        /// prints first and writes only on `--confirm`. Run it with no
        /// `--confirm` before starting work and it is a status report.
        #[arg(long, conflicts_with = "tag")]
        all: bool,
        /// Narrow a bulk pull to one audience; repeatable. A rule declaring no
        /// `applies_to` is taken whatever is asked for — the same safety
        /// default `build --scope` has, where narrowing can never withhold a
        /// rule that declared no audience.
        #[arg(long, requires = "all")]
        scope: Vec<String>,
        /// Also remove caches that are **gone or retired upstream**.
        ///
        /// Opt-in, because this is the one operation that deletes a file. It is
        /// safe for exactly one reason: a cache is regenerable, so dropping one
        /// loses nothing a later pull cannot restore. A rule you own and a fork
        /// you took are source, and the witness the removal path takes cannot
        /// be minted for either.
        #[arg(long, requires = "all")]
        prune: bool,
        /// What to call the upstream this copy came from.
        ///
        /// **Named, never located.** The path above says where the corpus sits
        /// on this machine today; this says whose it is, and it is what the
        /// cache records — a rule file that travels must not bake in one
        /// machine's layout.
        #[arg(long)]
        from: String,
        /// The date of the pull, `YYYY-MM-DD`. Given, never read from a clock,
        /// for the same reason `adopt --on` is.
        #[arg(long)]
        on: String,
        /// Write the cache. Without it, nothing is written.
        #[arg(long)]
        confirm: bool,
    },
    /// Prepare one rule to leave this machine, and show exactly what would go.
    ///
    /// Prints the contribution and writes **nothing** unless `--confirm` is
    /// given: the default is to show, because the only real control on what a
    /// published incident says is a person reading it. The raw `incident` and
    /// every recurrence are structurally absent from the output — see
    /// `contribute::Contribution`. Writes a file; transmits nothing.
    Contribute {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// The rule to contribute.
        #[arg(long)]
        tag: String,
        /// Path to the banned-terms list (salted digests; see
        /// `scripts/no-banned-names.sh` for the format).
        ///
        /// **Required, so a contribution with no list is unconstructible rather
        /// than a case somebody remembers to handle.** The script exits 2 when
        /// disarmed; here the disarmed state cannot be reached. The path is
        /// given rather than looked up in a home directory, because the tool
        /// consults no ambient state.
        #[arg(long)]
        terms: PathBuf,
        /// Which revision of this tag you are publishing.
        ///
        /// **Required, because a rule published without one can never be told
        /// it is stale.** A cache records the revision it holds; without a
        /// revision upstream there is nothing to compare against, `pull`
        /// refuses the rule outright, and the staleness signal is dead for it
        /// forever. Given here rather than read from the rule file because
        /// publication is the act that assigns it — and because a fork's own
        /// authority records the revision it was *forked at*, which is not the
        /// revision it is being published as.
        #[arg(long)]
        version: u32,
        /// Where to write the contribution. Only used with `--confirm`.
        #[arg(long, default_value = "contributions")]
        out: PathBuf,
        /// Write the file. Without it, the contribution is printed and nothing
        /// is written — two steps, so the text is read before it exists
        /// anywhere a `git push` could reach.
        #[arg(long)]
        confirm: bool,
    },
    /// Write this install's **anonymous** recurrence report into a cloned
    /// aggregate repository.
    ///
    /// An upstream tag, a bucketed count, a month, a status kind and a control
    /// kind. Nothing else — no title, no incident, no body, no path, no name,
    /// no day-level date. Prints what would go and writes only on `--confirm`;
    /// transmits nothing, because publishing it is a pull request you open.
    Report {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Path to your clone of the aggregate repository. **The pseudonym
        /// lives here**, in `reports/<install-id>.toml`, never on the machine:
        /// nothing in a home directory, nothing in the environment. Delete the
        /// clone and the pseudonym is gone.
        #[arg(long)]
        aggregate: PathBuf,
        /// The month this report covers, `YYYY-MM`. Given rather than read from
        /// a clock, like every other date this tool handles.
        #[arg(long)]
        generated: String,
        /// The pseudonym to use, **required only the first time**: after that it
        /// is read from the report already in the clone, so it is typed once
        /// rather than every run — a mistyped id on a later run would fork one
        /// install's history into two and inflate every count it appears in.
        #[arg(long)]
        install: Option<String>,
        /// Write the report into the clone. Without it, nothing is written.
        #[arg(long)]
        confirm: bool,
    },
    /// Recompute an aggregate from the reports in a cloned aggregate repository.
    ///
    /// **The scheduled job's command, and it reads only the clone.** No network,
    /// no fetch: reports arrive as pull requests, a job runs this over them, and
    /// the result is committed. Applies the k-floor — a rule below it does not
    /// appear at all, tag included — and prints both confounds beside the
    /// numbers, always.
    ///
    /// Nothing a `build` does depends on the result. An aggregate is never
    /// authoritative, and `tests/aggregate.rs` reads the emitters' source to
    /// make sure it stays that way.
    Aggregate {
        /// Path to the clone holding `reports/*.toml`.
        #[arg(long)]
        clone: PathBuf,
        /// The month the aggregate covers, `YYYY-MM`. Given, never clocked.
        #[arg(long)]
        generated: String,
        /// Write `aggregate.toml` into the clone. Without it, nothing is
        /// written — the same two steps as `report` and `contribute`.
        #[arg(long)]
        confirm: bool,
    },
    /// Report advisory lint findings (overlapping scope, home-slug collisions,
    /// dangling references). Writes nothing; exits non-zero if any are found.
    ///
    /// With `--upstream`, also prints the federation's **pokes** — what the
    /// corpus knows that this install might want to. A poke has no severity and
    /// never changes the exit code: it is news from elsewhere, and a signal
    /// that can fail a run has made federation required.
    Lint {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Lowest severity that makes the run fail. Findings below it are still
        /// printed — they are made non-fatal, never hidden.
        #[arg(long, value_enum, default_value_t = DenyLevel::Warning)]
        deny: DenyLevel,
        /// Path to a clone of the aggregate repository, to be poked from:
        /// `rules/*.md` is the upstream corpus, `reports/*.toml` the
        /// recurrence signal. **Without it there are no pokes at all**, and no
        /// warning about their absence — a solo install is the product, and a
        /// nag is a requirement with better manners.
        #[arg(long)]
        upstream: Option<PathBuf>,
        /// Which poke triggers to run; repeatable. Naming any **replaces** the
        /// default set (`class-covered`, `cache-behind`) rather than adding to
        /// it, so one flag says exactly what will fire.
        #[arg(long)]
        poke: Vec<String>,
        /// How many broadcast pokes one run may print. Reactive pokes are not
        /// capped: they follow evidence recorded here. `0` turns broadcast off
        /// entirely.
        #[arg(long)]
        poke_cap: Option<usize>,
        /// The control map, read to report a rule that names a `hook:` nothing
        /// places. Absent, every hook no detector defines is reported: louder,
        /// never quieter.
        #[arg(long, default_value = "controls.toml")]
        map: PathBuf,
    },
    /// Verify that the generated files under `--out` match what `build` would
    /// write from the current rules. Reads only, writes nothing; exits non-zero
    /// if any generated file is missing, hand-edited, stale, or shadowed by an
    /// unversioned file — the CI check that the committed tree is in sync.
    Verify {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// Output root the generated files were written under.
        #[arg(long, default_value = ".")]
        out: PathBuf,
        /// Comma-separated targets to verify; the same set `build` would emit.
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "claude,cursor,copilot,agents,claude-rules"
        )]
        targets: Vec<Target>,
        /// Only emit rules homed in this layer (its slug: `global`, `domain-<name>`,
        /// `project-<slug>`). A slug no rule is in is an error, not an empty emission.
        #[arg(long)]
        home: Option<String>,
        /// Narrow to one audience; repeatable. Must match the `--scope` the
        /// paired `build` used, or the two disagree about what should be on disk.
        #[arg(long)]
        scope: Vec<String>,
        /// Which rules layer the `claude-rules` target writes: `user` (every
        /// domain home — for `~/.claude/rules/` or a pack) or `project=<name>`
        /// (that project's home and nothing else). Defaults to the project named
        /// by the `--out` directory, so a repository's bare build writes its
        /// own layer and never another project's.
        #[arg(long)]
        rules_layer: Option<String>,
        /// `full` or `digest`: must match the `--rules-form` the paired `build`
        /// used, or the two disagree about what should be on disk.
        #[arg(long)]
        rules_form: Option<String>,
    },
    /// Resolve every control a `partial` or `graduated` rule names — does the
    /// hook, test or gate exist, and does anything run it? Reads only.
    ///
    /// Exits 0 when every control is RESOLVED_AND_WIRED; 1 when any is
    /// MISSING, RESOLVED_NOT_WIRED, UNMAPPED or COVERAGE_DISAGREES, the map
    /// places a control no rule names, or the controls pack has a fault; **2 when nothing failed but something was UNCHECKABLE** — a
    /// root or settings file was not supplied. A disarmed check is not a pass.
    ///
    /// Deliberately not part of bare `verify`: most controls live in other
    /// repositories, and the push gate must not depend on what is cloned
    /// beside this one.
    ///
    /// A control from the controls pack reads RESOLVED_AND_WIRED when its row
    /// and its cases are there and a gate runs them. That is proof on its cases,
    /// not that any project installed it: `relearn installed` reads that.
    Controls {
        /// Directory of `*.md` rule files.
        #[arg(long, default_value = "rules")]
        rules: PathBuf,
        /// The committed map from each control to its root and path. Its own
        /// directory is the root the map calls `here`.
        #[arg(long, default_value = "controls.toml")]
        map: PathBuf,
        /// Where a root named in the map is on this machine: `<name>=<path>`.
        /// Repeatable. A control under a root not given reads UNCHECKABLE.
        #[arg(long = "root")]
        roots: Vec<String>,
        /// A Claude Code settings file, whose `hooks` table says whether each
        /// hook script is registered. Without it a present hook is UNCHECKABLE.
        #[arg(long)]
        settings: Option<PathBuf>,
    },
    /// Say which controls of the controls pack a project's configuration files
    /// switch on, and which are missing. Reads only, and runs no tool.
    ///
    /// ON is read from Cargo's `[lints]` tables. Any other tool's file is only
    /// searched for the control's name, so it reads NAMED, and a copied type or
    /// test reads COPIED. One the pack's own file does not name reads DEFAULT.
    /// Exits 0 when every control is ON, 1 when any is MISSING or OFF, 2 when
    /// some are only NAMED, COPIED or DEFAULT.
    Installed(installed::InstalledArgs),
    /// Measure what a Claude Code session in a project loads at start: every
    /// instruction file, its size as the loader counts it, whether it is
    /// always resident or path-scoped, and whether relearn generated it.
    /// Reads only. Exits 0 clean, 1 on any finding (OVER_LIMIT, OVER_BUDGET,
    /// DUPLICATE_LAYER, FOREIGN_PROJECT_LAYER), 2 when the user share was not
    /// measured and `--project-only` did not say it is not the question.
    Budget(budget::BudgetArgs),
    /// Read live load logs (written by the load-log pack's hook) against what
    /// `build` would emit now, per home: COLD (never loaded in the window),
    /// STALE (loaded with a hash `build` would not write, and from which
    /// location class), SHADOWED (one home from two location classes), and
    /// LOADED counts. Reads only. Exits 0 clean, 1 on any finding, 2 when no
    /// relearn home loaded in the window at all.
    Loads(loads::LoadsArgs),
    /// Probes: what the runner should replay, and how a session it ran is
    /// judged. Read-only; the runner, `scripts/probe-run.sh`, is the only thing
    /// that starts a model.
    Probe {
        #[command(subcommand)]
        command: probe::ProbeCommand,
    },
}

/// An emission target. Only the variants that have a working emitter are
/// exposed, so selecting an unbuildable target is a `clap` parse error rather
/// than a runtime "not implemented" — the CLI never offers what it cannot do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Target {
    /// Claude skills, one per home layer (`skills/<home>/SKILL.md`).
    Claude,
    /// The same skills without the `project-*` ones, for a pack that other
    /// people install (`claude-pack/`). Beside `claude` it adds nothing.
    ClaudeShared,
    /// Cursor rules, one per rule (`.cursor/rules/<tag-body>.mdc`).
    Cursor,
    /// GitHub Copilot instructions, one concatenated file
    /// (`.github/copilot-instructions.md`).
    Copilot,
    /// GitHub Copilot path-scoped instructions, one file per home
    /// (`.github/instructions/<home>.instructions.md`) carrying an `applyTo`
    /// glob, so a home attaches only to the files it is about.
    ///
    /// The alternative shape to `copilot`, not an addition to it: installing
    /// both states every rule twice. `copilot` is right for a small corpus;
    /// this is right once a repository would otherwise carry a domain it does
    /// not work in.
    CopilotPaths,
    /// A single `AGENTS.md` at the repository root.
    Agents,
    /// A project-layer `CLAUDE.md` (project-home rules only).
    ClaudeRules,
    /// Claude Code hook scripts compiled from rules' `[[detector]]` tables
    /// (`hooks/<name>.sh`), a fixture runner and a settings snippet.
    ///
    /// **Explicit only**, never in the default list: the pack is copied by a
    /// person and installed by hand, and a shell emitter's first defect must
    /// not block an unrelated push.
    Hooks,
    /// The live load log: a hook that appends one line per skill and
    /// instruction-file load, its fixture runner and its settings snippet
    /// (`hooks/relearn-load-log.sh`). The same for every corpus. **Explicit
    /// only**, for the reason `hooks` is.
    LoadLog,
    /// Repository gates compiled from rules' gate `[[detector]]` tables
    /// (`gates/<name>.sh`) and their fixture runner, for a consuming
    /// repository's own gate to call. **Explicit only**, for the reason
    /// `hooks` is.
    Repo,
}

/// The lowest [`lint::Severity`] that makes `relearn lint` exit non-zero.
///
/// A CLI-local enum rather than a `ValueEnum` derive on `lint::Severity`: the
/// domain type must not learn about `clap`, and the CLI's vocabulary is free to
/// differ from the domain's (there is deliberately no `--deny info`, because
/// `Info` findings are advisory by definition and a level nobody should select
/// is a level that should not exist).
///
/// **Why this flag exists** (2026-09-06). Every finding until now was a
/// structural defect fixable by editing the library, so "any finding fails the
/// run" was the whole policy. `UnheldRecurrence` is the first that is
/// legitimately long-lived: it says a rule needs promoting to a stronger
/// control, and building that control may be work in another repository
/// entirely. Blocking CI on it produces a permanently-red gate, and an
/// always-red check is a muted check (`[R:xplat-fixtures]`). The default is
/// unchanged, so no existing invocation became permissive by accident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum DenyLevel {
    /// Fail on any `Warning` or `Error` finding. The default, and the
    /// behaviour of every `relearn lint` invocation before this flag existed.
    Warning,
    /// Fail only on `Error` — a finding that makes the *emitted tree* wrong.
    /// Warnings are printed and do not fail the run.
    Error,
}

/// How `list` prints.
///
/// The `Tsv` variant exists because a consumer outside this repository —
/// stochos-lab's rules ledger — was maintaining its own hand-written list of
/// which rules exist, drifting to 23 of 84 while nothing failed. A second list
/// of the corpus is the P2 violation this tool exists to prevent, and the only
/// way to retire it is to make the corpus answerable as *data* rather than only
/// as prose a person reads.
///
/// **No free prose is emitted, and that is a decision rather than an omission.**
/// A rule's `incident` is a verbatim quotation from a private working session
/// (`[R:names-travel-with-the-quote]`), so piping it into another repository's
/// generated artefact would carry names past the gate holding them. What travels
/// is the structured facts a reviewer needs; the human précis beside each row in
/// a consumer's ledger stays hand-authored there, where its author can see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ListFormat {
    /// `tag  [home]  title` — for a person reading the corpus.
    Lines,
    /// One tab-separated record per rule, with a `#`-prefixed header naming the
    /// columns, so a consumer can find a field by name instead of by position
    /// and adding a column later does not silently shift someone's `cut -f`.
    Tsv,
}

/// A field that is about to be written into a tab-separated record.
///
/// TSV has no escape, so a tab or a newline inside a value does not corrupt the
/// value — it silently invents a column or a row, and the consumer reads
/// well-formed nonsense. Every field goes through here, so an unprintable
/// record is refused loudly rather than emitted quietly `[R:parse-dont-validate]`.
fn tsv_field<'a>(tag: &RuleTag, column: &str, value: &'a str) -> Result<&'a str, CliError> {
    if value.contains('\t') || value.contains('\n') || value.contains('\r') {
        return Err(CliError::TsvField {
            tag: tag.as_str().to_owned(),
            column: column.to_owned(),
        });
    }
    Ok(value)
}

impl DenyLevel {
    /// The domain severity this level denies from.
    fn threshold(self) -> lint::Severity {
        match self {
            DenyLevel::Warning => lint::Severity::Warning,
            DenyLevel::Error => lint::Severity::Error,
        }
    }
}

/// Anything the CLI can fail with. Each variant is transparent over the typed
/// error from the module that produced it; the binary edge turns it into a
/// diagnostic and a non-zero exit.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// A `probe` subcommand failed.
    #[error(transparent)]
    Probe(#[from] ProbeCliError),
    /// `relearn budget` could not measure.
    #[error(transparent)]
    Budget(#[from] BudgetCliError),
    /// `relearn installed` could not read.
    #[error(transparent)]
    Installed(#[from] InstalledCliError),
    /// `relearn loads` could not read.
    #[error(transparent)]
    Loads(#[from] LoadsCliError),
    /// `--home` names a home the selected rules layer does not carry, so a
    /// `claude-rules`-only build would write nothing.
    #[error(
        "--home {home} emits nothing into the {layer} rules layer; a domain home belongs in --rules-layer user, a project home in --rules-layer project=<name>"
    )]
    HomeNotInRulesLayer {
        /// The home asked for.
        home: String,
        /// The layer that does not carry it.
        layer: String,
    },
    /// `--rules-layer` is neither `user` nor `project=<name>`.
    #[error("--rules-layer `{given}`: expected `user` or `project=<name>`")]
    RulesLayerArg {
        /// What was given.
        given: String,
    },
    /// `--rules-form` is neither `full` nor `digest`.
    #[error("--rules-form `{given}`: expected `full` or `digest`")]
    RulesFormArg {
        /// What was given.
        given: String,
    },
    /// No `--rules-layer` was given and the `--out` directory has no name to
    /// take the project's from. Refused rather than defaulted to `user`: a
    /// guess here writes domain layers into a tree that loads them already.
    #[error(
        "{out:?} names no project for the claude-rules target; pass --rules-layer user or --rules-layer project=<name>"
    )]
    NoProjectForOut {
        /// The output root given.
        out: PathBuf,
    },
    /// Loading the rules directory failed.
    #[error(transparent)]
    Load(#[from] LoadError),
    /// The library failed cross-rule validation.
    #[error(transparent)]
    Validate(#[from] ValidationError),
    /// A detector fires on a file relearn itself reads or writes: its scope is
    /// wide enough to read its own definitions. Each one is printed first.
    #[error(
        "{count} detector self-match(es): a detector would fire on a rule file or an emitted file; narrow its `files` or add an `exclude`"
    )]
    DetectorSelfMatch { count: usize },
    /// Writing the emitted files failed.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// Verifying the generated tree hit an I/O failure (not mere drift, which is
    /// a report, not an error).
    #[error(transparent)]
    Verify(#[from] VerifyError),
    /// A field destined for a TSV record holds a tab, a newline or a carriage
    /// return. Refused rather than escaped or stripped: escaping invents a
    /// dialect the consumer did not agree to, and stripping changes the value
    /// while reporting success.
    #[error(
        "rule `{tag}`: the `{column}` field contains a tab or newline, which \
         tab-separated output cannot carry — use `--format lines`, or take the \
         control character out of the rule"
    )]
    TsvField {
        /// The rule whose field cannot be written.
        tag: String,
        /// The column that holds it.
        column: String,
    },
    /// `--home` named a home layer no rule is in.
    ///
    /// Loud rather than empty **on purpose**. Emitting nothing would look like
    /// success, and `verify --home` over an empty expected set would pass
    /// trivially — a gate reporting success while checking nothing, which is the
    /// failure class this repository exists to catch. `list --home` may print
    /// nothing because printing nothing *is* its answer; a build or a gate has
    /// no such reading.
    #[error("no rule is homed in {requested} (known: {})", known.join(", "))]
    UnknownHome {
        /// The slug as given on the command line.
        requested: String,
        /// Every home slug the library does contain, sorted and deduplicated.
        known: Vec<String>,
    },
    /// `adopt --tag` was not a well-formed rule tag.
    #[error("--tag: {0}")]
    Tag(RuleTagError),
    /// `adopt --on` was not a well-formed date.
    ///
    /// The date is given rather than read from a clock: the tool consults no
    /// ambient state, and a clock would also make adoption unreproducible.
    #[error("--on: {0}")]
    AdoptDate(DateError),
    /// `adopt --tag` named a rule the library does not hold.
    #[error("no rule in this library carries the tag {requested}")]
    NoSuchRule {
        /// The tag as given on the command line.
        requested: String,
    },
    /// The rule named is not a cache, so there is nothing to fork.
    #[error(transparent)]
    Adopt(AdoptError),
    /// A rule that is not editable reached the write path. Unreachable through
    /// `adopt` — adoption is what makes a rule editable — and kept because the
    /// witness returns a `Result` that no caller may discard by `unwrap`.
    #[error(transparent)]
    NotEditable(CachedIsNotEditable),
    /// Writing a rule file failed.
    #[error(transparent)]
    RuleWrite(#[from] RuleWriteError),
    /// A report in the clone could not be read into the aggregate.
    ///
    /// Reports come from strangers, so this is a refusal rather than a skip: an
    /// aggregate that ignored what it could not parse would publish a count
    /// quietly missing whoever wrote it.
    #[error(transparent)]
    Aggregate(AggregateError),
    /// `report --generated` was not a well-formed `YYYY-MM`.
    #[error("--generated: {0}")]
    ReportMonth(MonthError),
    /// `report --install` was not a well-formed pseudonym.
    #[error("--install: {0}")]
    InstallId(InstallIdError),
    /// The clone holds no report yet and no pseudonym was given.
    ///
    /// Required only the first time: after that the clone remembers, which is
    /// what keeps a mistyped id from forking one install's history into two.
    #[error(
        "this clone holds no report yet — pass --install <eight hex characters> once, \
         and it will be read from the clone from then on"
    )]
    NoInstallId,
    /// `--install` disagreed with the pseudonym already in the clone.
    ///
    /// Refused rather than honoured: silently switching pseudonyms is how one
    /// install becomes two in the aggregate, inflating every count it appears
    /// in — the confound §8 already warns about, manufactured by a typo.
    #[error(
        "this clone already reports as {found}, but --install says {given} — \
         refusing to switch pseudonyms, which would count one install as two"
    )]
    InstallIdConflict {
        /// The pseudonym found in the clone.
        found: String,
        /// The pseudonym given on the command line.
        given: String,
    },
    /// The clone holds several reports, so which install this is cannot be read
    /// from it. Two pseudonyms in one clone means two installs sharing it, and
    /// picking one would attribute this install's recurrences to the other.
    #[error(
        "this clone holds {count} reports, so it cannot say which install this is — \
         use one clone per install"
    )]
    SeveralInstallIds {
        /// How many were found.
        count: usize,
    },
    /// The banned-terms list could not be read.
    #[error("--terms {path:?}: {source}")]
    TermsUnreadable {
        /// The list path as given.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The banned-terms list could not arm the matcher.
    #[error(transparent)]
    Terms(ScrubError),
    /// The rule may not be contributed.
    #[error(transparent)]
    NotContributable(NotContributable),
    /// A protected name appears in text that would have left the machine.
    ///
    /// **The diagnostic names the field and the location, never the match** —
    /// printing it would move the exposure into a terminal, a CI log or a
    /// session transcript rather than closing it
    /// (`[R:report-the-hit-not-the-match]`).
    #[error("`{field}` contains a protected name — {detail}; rewrite it and try again")]
    BannedName {
        /// Which authored field the hit was in.
        field: &'static str,
        /// Location and length, from `scrub::Hit` — never the term.
        detail: String,
    },
    /// The contribution file could not be written.
    #[error("{path:?}: {source}")]
    ContributionWrite {
        /// The path at fault.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// `--scope` was not a well-formed scope.
    ///
    /// Deliberately **not** `#[from]`: the derived `source` would make
    /// [`report`] print the same sentence twice, once as the error and once as
    /// its own cause. The prefix is what the reader needs — which flag was
    /// wrong — so it is kept and the redundant chain is not.
    #[error("--scope: {0}")]
    Scope(ScopeTagError),
    /// `--scope` named an audience no rule in the library declares.
    ///
    /// Loud for a **different reason** than [`CliError::UnknownHome`], and the
    /// difference is worth stating because it is sharper. An unknown home
    /// produces an empty emission, which at least looks wrong. An unknown scope
    /// produces an emission that is *quietly missing every scoped rule* while
    /// every unscoped one is still there — output that looks like success. A
    /// mistyped `--scope rsut` must fail rather than ship a tree with the Rust
    /// corpus silently absent from it.
    #[error("no rule declares scope {requested} ({})", declared(known))]
    UnknownScope {
        /// The scope as given on the command line.
        requested: String,
        /// Every scope the library does declare, sorted and deduplicated.
        known: Vec<String>,
    },
    /// `--poke` or `--poke-cap` was given without `--upstream`.
    ///
    /// Refused rather than ignored. There is nothing to poke from without a
    /// clone, so the flag would do nothing — and a flag that silently does
    /// nothing reads, to whoever wrote the command, as a feature that ran.
    #[error(
        "--poke and --poke-cap need --upstream: a poke is read out of a clone of the aggregate \
         repository, and there is nothing to read without one"
    )]
    PokeWithoutUpstream,
    /// `--from` was not a well-formed source identifier.
    ///
    /// Not `#[from]`, for the same reason [`CliError::Scope`] is not: the
    /// derived source would print the same sentence twice.
    #[error("--from: {0}")]
    Source(EmptyText),
    /// A `new` text field was empty. The message names the field, because
    /// `EmptyText` already carries it.
    #[error(transparent)]
    Text(EmptyText),
    /// `new --home` was not one of the four authorable forms.
    #[error(
        "--home `{requested}` is not a home (expected `global`, `domain=<name>`, \
         `org=<name>` or `project=<path>`)"
    )]
    UnknownHomeSpec {
        /// What was asked for.
        requested: String,
    },
    /// `new --home` named a kind with an empty value.
    #[error("--home: {0}")]
    HomeText(EmptyText),
    /// A `new` date field did not parse. Names which one, because `new` takes
    /// two of them and a range error that does not say which is a guess.
    #[error("--{field}: {source}")]
    FieldDate {
        /// The flag, without its dashes.
        field: &'static str,
        /// The underlying date error.
        source: DateError,
    },
    /// `new` was given a mandate's approval in part. All three of `--approved-by`,
    /// `--approval-control` and `--approved-on` are required together, because a
    /// mandate with a half-built signature is the unenforced guarantee `Approval`
    /// exists to prevent.
    #[error(
        "a mandate needs all three of --approved-by, --approval-control and --approved-on, \
         or none of them"
    )]
    PartialApproval,
    /// `new` was given neither a literal nor a file for a required prose field.
    ///
    /// Refused rather than defaulted: a rule whose body or incident is a
    /// placeholder parses, emits, and says nothing — which is the silently
    /// useless rule the provenance requirement exists to prevent.
    #[error("--{field} or --{field}-file is required")]
    MissingProse {
        /// The field, without its dashes.
        field: &'static str,
    },
    /// A `new` prose file could not be read. Names the field and the path.
    #[error("--{field}-file {}: {source}", path.display())]
    ReadProse {
        /// The field, without its dashes.
        field: &'static str,
        /// The path that could not be read.
        path: PathBuf,
        /// The underlying I/O error.
        source: std::io::Error,
    },
    /// The same audience was given twice to `new --scope`.
    ///
    /// A parse error for the same reason it is in a rule file: one written
    /// intent with two behaviours, where the second entry is silently inert.
    #[error("--scope `{scope}` is given twice")]
    DuplicateScope {
        /// The repeated audience.
        scope: String,
    },
    /// The origin, its approval and its source did not describe a valid origin.
    #[error("--origin: {0}")]
    Origin(OriginError),
    /// `new` was asked to create a rule whose file already exists.
    ///
    /// Refused rather than overwritten, and this is the one refusal `new` adds
    /// over the shared write guard. That guard permits replacing the *same*
    /// rule, because `adopt` must; a create must not, since replacing a rule
    /// silently discards the incident, the recurrences and the body that made it
    /// worth having — a correction lost, which is the failure this tool exists
    /// to prevent.
    /// The message says only what is known — that the path is taken. It does
    /// **not** say a rule is there, because this fires before anything has
    /// parsed the file and the occupant may be a rule, a cache, or something
    /// unrelated. Naming it would be a guess printed as a fact.
    #[error(
        "{tag} would be written to {}, and something is already there — \
         `new` never writes over anything; edit it, or `adopt` it if it is a cache",
        path.display()
    )]
    RuleExists {
        /// The tag that is already taken.
        tag: String,
        /// The occupied path.
        path: PathBuf,
    },
    /// The upstream rule cannot be taken as a cache. Carries the refusal, which
    /// says which of the four it was and what to do instead.
    #[error(transparent)]
    NotPullable(NotPullable),
    /// `pull` was given neither a tag nor `--all`.
    ///
    /// Refused rather than treated as a no-op: a command that does nothing
    /// reads, to whoever typed it, as one that ran.
    #[error(
        "pull needs either --tag <tag> for one rule, or --all for the whole shared corpus \n         (with --scope to narrow it and --prune to drop what is gone or retired upstream)"
    )]
    PullNeedsATagOrAll,
    /// The revision asked for does not supersede what the destination already
    /// publishes. Carries both numbers, because a contributor told only
    /// "refused" has to go and look up the one the tool has just read.
    #[error(transparent)]
    NotSuperseding(NotSuperseding),
    /// `--poke` named a trigger that does not exist.
    ///
    /// Not `#[from]`, for the same reason [`CliError::Scope`] is not: the
    /// derived source would print the same sentence twice.
    #[error("--poke: {0}")]
    PokeTrigger(UnknownTrigger),

    /// A read for `controls` failed: the map, the settings, or a root.
    #[error(transparent)]
    ControlRead(#[from] ControlReadError),

    /// `--root` without `<name>=<path>`.
    #[error("--root `{0}`: expected `<name>=<path>`")]
    RootSpec(String),

    /// `--root` with a malformed name.
    #[error("--root: {0}")]
    RootName(MapError),

    /// One root given twice, or the map's own `here` root given at all — two
    /// answers to where one root is.
    #[error("--root `{0}` is given twice, or is the map's own `here` root")]
    DuplicateRoot(RootName),

    /// A root no control in the map lives under. Refused rather than ignored:
    /// a typo here would otherwise leave every control under the real name
    /// UNCHECKABLE, with nothing pointing at the typo.
    #[error("--root `{root}`: the map places no control there (it names: {mapped})")]
    UnknownRoot {
        /// The root as given.
        root: RootName,
        /// The roots the map does name.
        mapped: String,
    },
}

/// Render the declared-scope list for [`CliError::UnknownScope`].
///
/// An empty list is its own message rather than an empty parenthesis: "declared
/// scopes: " followed by nothing tells a reader the lookup failed, not that
/// scoping is unused in this library, and those call for different fixes.
fn declared(known: &[String]) -> String {
    if known.is_empty() {
        "no rule in this library declares `applies_to`".to_owned()
    } else {
        format!("declared: {}", known.join(", "))
    }
}

/// Parse the command line, dispatch, and turn the outcome into a process exit.
/// Diagnostics go to stderr; the success summary goes to stdout.
#[must_use = "the exit code is the command's verdict; return it from main"]
pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let unread = cli.command.exit_when_unread();
    match dispatch(cli.command) {
        Ok(code) => code,
        Err(err) => {
            report_error(&err);
            unread
        }
    }
}

impl Command {
    /// The exit code of a run that failed before it reached a verdict.
    ///
    /// For the commands whose 1 means "a finding", that is 2: a map that does not
    /// parse is not a missing control, and a caller that reads 1 as "act on the
    /// finding" would act on nothing. Exhaustive, so a new command says which.
    fn exit_when_unread(&self) -> ExitCode {
        match self {
            Command::Controls { .. }
            | Command::Budget(_)
            | Command::Installed(_)
            | Command::Loads(_) => ExitCode::from(2),
            Command::Check { .. }
            | Command::Build { .. }
            | Command::List { .. }
            | Command::New { .. }
            | Command::Adopt { .. }
            | Command::Pull { .. }
            | Command::Contribute { .. }
            | Command::Report { .. }
            | Command::Aggregate { .. }
            | Command::Lint { .. }
            | Command::Verify { .. }
            | Command::Probe { .. } => ExitCode::FAILURE,
        }
    }
}

/// Dispatch a command. Most commands return `ExitCode::SUCCESS` on the happy
/// path; `lint` returns `FAILURE` when it reports findings (without any error).
fn dispatch(command: Command) -> Result<ExitCode, CliError> {
    match command {
        Command::Check { rules } => {
            Ok(match check(&rules)? {
                Checked::Valid => ExitCode::SUCCESS,
                // Not 1: no rule is wrong. Not 0: none was read.
                Checked::NoRule => ExitCode::from(2),
            })
        }
        Command::Build {
            rules,
            out,
            targets,
            home,
            scope,
            rules_layer,
            rules_form,
        } => {
            let layer = rules_layer_for(rules_layer.as_deref(), &out, &targets)?;
            let form = rules_form_for(rules_form.as_deref())?;
            build(
                &rules,
                &out,
                &targets,
                home.as_deref(),
                &scope,
                &layer,
                form,
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Command::List {
            rules,
            home,
            scope,
            format,
        } => {
            list(&rules, home.as_deref(), &scope, format)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::New {
            rules,
            tag,
            title,
            error_class,
            home,
            on,
            origin,
            source,
            approved_by,
            approval_control,
            approved_on,
            incident,
            incident_file,
            body,
            body_file,
            scope,
            dry_run,
        } => {
            new_rule(NewRule {
                rules: &rules,
                tag: &tag,
                title: &title,
                error_class: &error_class,
                home: &home,
                on: &on,
                origin: &origin,
                source: source.as_deref(),
                approved_by: approved_by.as_deref(),
                approval_control: approval_control.as_deref(),
                approved_on: approved_on.as_deref(),
                incident: incident.as_deref(),
                incident_file: incident_file.as_deref(),
                body: body.as_deref(),
                body_file: body_file.as_deref(),
                scope: &scope,
                dry_run,
            })?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Adopt { rules, tag, on } => {
            adopt(&rules, &tag, &on)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Pull {
            rules,
            upstream,
            tag,
            all,
            scope,
            prune,
            from,
            on,
            confirm,
        } => match (tag, all) {
            (Some(tag), _) => pull(&rules, &upstream, &tag, &from, &on, confirm),
            (None, true) => pull_all(&rules, &upstream, &scope, &from, &on, prune, confirm),
            // Neither is a command that would do nothing, and a command that
            // does nothing reads to whoever typed it as one that ran.
            (None, false) => Err(CliError::PullNeedsATagOrAll),
        },
        Command::Contribute {
            rules,
            tag,
            terms,
            version,
            out,
            confirm,
        } => contribute(&rules, &tag, &terms, Version::new(version), &out, confirm),
        Command::Report {
            rules,
            aggregate,
            generated,
            install,
            confirm,
        } => report(&rules, &aggregate, &generated, install.as_deref(), confirm),
        Command::Aggregate {
            clone,
            generated,
            confirm,
        } => aggregate(&clone, &generated, confirm),
        Command::Lint {
            rules,
            deny,
            upstream,
            poke,
            poke_cap,
            map,
        } => lint_rules(&rules, deny, upstream.as_deref(), &poke, poke_cap, &map),
        Command::Verify {
            rules,
            out,
            targets,
            home,
            scope,
            rules_layer,
            rules_form,
        } => {
            let layer = rules_layer_for(rules_layer.as_deref(), &out, &targets)?;
            let form = rules_form_for(rules_form.as_deref())?;
            verify(
                &rules,
                &out,
                &targets,
                home.as_deref(),
                &scope,
                &layer,
                form,
            )
        }
        Command::Controls {
            rules,
            map,
            roots,
            settings,
        } => controls(&rules, &map, &roots, settings.as_deref()),
        Command::Probe { command } => probe::dispatch(command),
        Command::Budget(args) => Ok(budget::run(&args)?),
        Command::Installed(args) => Ok(installed::run(&args)?),
        Command::Loads(args) => loads::run(&args),
    }
}

/// Parse `--root <name>=<path>` arguments against the map: each name well
/// formed, given once, not the map's own `here`, and named by the map.
fn parse_roots(map: &ControlMap, specs: &[String]) -> Result<Vec<(RootName, PathBuf)>, CliError> {
    let mapped = map.roots();
    let mut roots: Vec<(RootName, PathBuf)> = Vec::new();
    for spec in specs {
        let (name, path) = spec
            .split_once('=')
            .ok_or_else(|| CliError::RootSpec(spec.to_owned()))?;
        let name = RootName::parse(name).map_err(CliError::RootName)?;
        if &name == map.here() || roots.iter().any(|(seen, _)| seen == &name) {
            return Err(CliError::DuplicateRoot(name));
        }
        if !mapped.contains(&name) {
            let mapped = mapped
                .iter()
                .map(|r| r.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(CliError::UnknownRoot { root: name, mapped });
        }
        roots.push((name, PathBuf::from(path)));
    }
    Ok(roots)
}

/// `controls`: resolve every named control and print one verdict per control.
/// Writes nothing. Exit 0 pass, 1 fail, 2 disarmed.
fn controls(
    rules: &Path,
    map_path: &Path,
    root_specs: &[String],
    settings: Option<&Path>,
) -> Result<ExitCode, CliError> {
    let validated = fsio::load_rules(rules)?.validate()?;
    // Merged before the snapshot, so the pack's scripts are read like any
    // other placed control.
    let map = fsio::read_control_map(map_path)?
        .with_detectors(&validated)
        .map_err(|source| {
            CliError::ControlRead(fsio::ControlReadError::Map {
                path: map_path.to_path_buf(),
                source,
            })
        })?;
    let roots = parse_roots(&map, root_specs)?;
    let here = match map_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        Some(_) | None => Path::new("."),
    };
    let snapshot = fsio::snapshot(&map, here, &roots)?;
    let registry = settings.map(fsio::read_settings).transpose()?;
    let resolution = resolve::resolve(&validated, &map, &snapshot, registry.as_ref());

    for row in resolution.rows() {
        let place = match (row.location(), map.pack()) {
            (Some(loc), _) => format!("{}:{}", loc.root(), loc.artefact().primary()),
            (None, Some(pack)) if row.control().kind().is_from_pack() => {
                format!("{}:{}", map.here(), pack.dir())
            }
            (None, _) => String::new(),
        };
        outln!(
            "{:<18}  {}  {}:{}  [{}] {}",
            row.verdict().label(),
            row.tag(),
            row.control().kind().prefix(),
            row.control().name(),
            place,
            row.verdict()
        );
    }
    for fault in resolution.pack_faults() {
        outln!("PACK_FAULT          {fault}");
    }
    for stale in resolution.unclaimed() {
        outln!("STALE_MAP_ENTRY     {stale}  — controls map places it and no rule names it");
    }
    // Reported, never graded: the rule does not name the control yet, and
    // naming it is a status change that is the operator's to make.
    for p in resolution.proposals() {
        let place = format!(
            "{}:{}",
            p.location().root(),
            p.location().artefact().primary()
        );
        if p.is_open() {
            outln!(
                "PROPOSED            {}  {}  [{}] {}: {}",
                p.tag(),
                p.control(),
                place,
                p.verdict().label(),
                p.verdict()
            );
        } else {
            outln!(
                "STALE_PROPOSAL      {}  {}  [{}] {}",
                p.tag(),
                p.control(),
                place,
                p.standing()
            );
        }
    }
    let count = |label: &str| {
        resolution
            .rows()
            .iter()
            .filter(|r| r.verdict().label() == label)
            .count()
    };
    let summary = format!(
        "{} control(s): {} wired, {} not wired, {} missing, {} uncheckable, {} unmapped, {} disagreeing, {} stale map entries; {} proposal(s), {} stale; {} pack control(s) no status names, {} pack fault(s)",
        resolution.rows().len(),
        count("RESOLVED_AND_WIRED"),
        count("RESOLVED_NOT_WIRED"),
        count("MISSING"),
        count("UNCHECKABLE"),
        count("UNMAPPED"),
        count("COVERAGE_DISAGREES"),
        resolution.unclaimed().len(),
        resolution.proposals().len(),
        resolution
            .proposals()
            .iter()
            .filter(|p| !p.is_open())
            .count(),
        resolution.pack_offers(),
        resolution.pack_faults().len()
    );
    Ok(match resolution.outcome() {
        Outcome::Pass => {
            outln!("PASS: {summary}");
            ExitCode::SUCCESS
        }
        Outcome::Fail => {
            outln!("FAIL: {summary}");
            ExitCode::FAILURE
        }
        Outcome::Disarmed => {
            outln!("DISARMED (exit 2, not a pass): {summary}");
            ExitCode::from(2)
        }
    })
}

/// What `check` found in a corpus that it could read.
#[derive(Debug)]
enum Checked {
    /// Every rule is valid, and there is at least one.
    Valid,
    /// There is no rule, so nothing was checked.
    NoRule,
}

/// `check`: load and validate; write nothing.
fn check(rules: &Path) -> Result<Checked, CliError> {
    let validated = fsio::load_rules(rules)?.validate()?;
    if validated.is_empty() {
        eprintln!(
            "UNCHECKED: {} holds no rule file (*.md, and folders inside it are not read), \
             so nothing was checked. This is not a pass.",
            rules.display()
        );
        return Ok(Checked::NoRule);
    }
    // Every detector's fixtures already ran while parsing. What parsing cannot
    // see is the corpus around them: run each detector as a write of every rule
    // file and of every file any target emits, where each would land.
    let sources: Vec<(String, String)> = fsio::read_rule_sources(rules)?
        .into_iter()
        .map(|(name, text)| (format!("rules/{name}"), text))
        .collect();
    // The hooks and repo targets' files come with their roles, so the sweep
    // can skip a detector's own script and a runner by identity, not by path.
    let other_targets: Vec<Target> = Target::value_variants()
        .iter()
        .copied()
        .filter(|t| *t != Target::Hooks && *t != Target::Repo)
        .collect();
    let every_layer = emit::claude_rules::layers_of(&validated);
    // The full form: the sweep reads the most text any destination can receive,
    // and a digest's text is a subset of it.
    let emitted = emit_selected(&validated, &other_targets, &every_layer, RulesForm::Full);
    let hooks = emit::hooks::emit_with_roles(&validated);
    let repo = emit::repo::emit_with_roles(&validated);
    let mut files: Vec<emit::hooks::Swept<'_>> = sources
        .iter()
        .map(|(path, text)| emit::hooks::Swept::source(path, text))
        .collect();
    files.extend(emitted.iter().map(emit::hooks::Swept::emitted));
    files.extend(hooks.iter().map(|(f, r)| emit::hooks::Swept::hook(f, r)));
    files.extend(repo.iter().map(|(f, r)| emit::hooks::Swept::hook(f, r)));
    let matches = emit::hooks::self_matches(&validated, &files);
    for m in &matches {
        outln!(
            "self-match: detector `{}` fires on {}",
            m.detector(),
            m.file()
        );
    }
    if !matches.is_empty() {
        return Err(CliError::DetectorSelfMatch {
            count: matches.len(),
        });
    }
    outln!(
        "ok: {} rule(s) validated; every detector's fixtures pass, and none fires on a rule file or an emitted file",
        validated.len()
    );
    Ok(Checked::Valid)
}

/// A `claude-rules`-only build narrowed to one home that emits nothing is
/// refused, not reported as success. The home exists (`--home` already refused
/// one that does not), so the layer does not admit it: `--home domain-rust`
/// built into a project layer. Writing nothing and exiting 0 there is a gate
/// that reports success while doing nothing, and `verify` would pass it too.
fn refuse_an_empty_rules_layer(
    targets: &[Target],
    home: Option<&str>,
    layer: &[RulesLayer],
    files: &[OutputFile],
) -> Result<(), CliError> {
    let only_rules_layer = targets.iter().all(|t| *t == Target::ClaudeRules);
    match (home, only_rules_layer && files.is_empty()) {
        (Some(home), true) => Err(CliError::HomeNotInRulesLayer {
            home: home.to_owned(),
            layer: layer.first().map_or_else(String::new, describe_layer),
        }),
        (None | Some(_), _) => Ok(()),
    }
}

fn describe_layer(layer: &RulesLayer) -> String {
    match layer {
        RulesLayer::User => "user".to_owned(),
        RulesLayer::Project(slug) => slug.as_str().to_owned(),
    }
}

/// The rules layer `build` and `verify` write, parsed once at the perimeter.
/// Empty when `claude-rules` is not selected, since no other target has one.
///
/// The default is the project the `--out` directory is named for, because a
/// rules layer is loaded from where it is written: the bare build of a
/// repository then writes that repository's own layer, and a clone under a
/// different name emits nothing for it — which `verify` reports as an orphan,
/// loudly, rather than as another project's layer, silently.
fn rules_layer_for(
    given: Option<&str>,
    out: &Path,
    targets: &[Target],
) -> Result<Vec<RulesLayer>, CliError> {
    let layer = match given {
        Some("user") => RulesLayer::User,
        Some(other) => other
            .strip_prefix("project=")
            .and_then(|name| RulesLayer::project(name).ok())
            .ok_or_else(|| CliError::RulesLayerArg {
                given: other.to_owned(),
            })?,
        None if !targets.contains(&Target::ClaudeRules) => return Ok(Vec::new()),
        None => fsio::directory_name(out)
            .and_then(|name| RulesLayer::project(&name).ok())
            .ok_or_else(|| CliError::NoProjectForOut {
                out: out.to_path_buf(),
            })?,
    };
    Ok(if targets.contains(&Target::ClaudeRules) {
        vec![layer]
    } else {
        Vec::new()
    })
}

/// `--rules-form`, absent meaning `full`.
fn rules_form_for(given: Option<&str>) -> Result<RulesForm, CliError> {
    match given {
        None => Ok(RulesForm::Full),
        Some(text) => RulesForm::parse(text).ok_or_else(|| CliError::RulesFormArg {
            given: text.to_owned(),
        }),
    }
}

/// Emit the deduplicated set of files for the selected targets. Shared by
/// `build` (which writes them) and `verify` (which compares them to disk), so
/// the two commands can never disagree about what the emitted set is.
fn emit_selected(
    validated: &Library<Validated>,
    targets: &[Target],
    layers: &[RulesLayer],
    form: RulesForm,
) -> Vec<OutputFile> {
    // Deduplicate so `--targets claude,claude` does not emit the same file twice.
    let unique: BTreeSet<Target> = targets.iter().copied().collect();
    let mut files = Vec::new();
    for target in unique {
        match target {
            Target::Claude => files.extend(emit::claude::emit(validated)),
            // `claude` writes these files too: once is enough.
            Target::ClaudeShared if targets.contains(&Target::Claude) => {}
            Target::ClaudeShared => files.extend(emit::claude::emit_shared(validated)),
            Target::Cursor => files.extend(emit::cursor::emit(validated)),
            Target::Copilot => files.extend(emit::copilot::emit(validated)),
            Target::CopilotPaths => files.extend(emit::copilot_paths::emit(validated)),
            Target::Agents => files.extend(emit::agents::emit(validated)),
            Target::ClaudeRules => {
                for layer in layers {
                    files.extend(emit::claude_rules::emit_as(validated, layer, form));
                }
            }
            Target::Hooks => files.extend(emit::hooks::emit(validated)),
            Target::LoadLog => files.extend(emit::load_log::emit()),
            Target::Repo => files.extend(emit::repo::emit(validated)),
        }
    }
    files
}

/// Restrict a validated library to one home layer, or fail loudly if that layer
/// holds no rule. `build` and `verify` share this so they can never disagree
/// about which rules are in scope — the same reason they share `emit_selected`.
fn restrict_to_home(
    validated: &Library<Validated>,
    home: Option<&str>,
) -> Result<Library<Validated>, CliError> {
    let Some(slug) = home else {
        return Ok(validated.filter(|_| true));
    };
    let filtered = validated.filter(|r| HomeSlug::of(r.home()).as_str() == slug);
    if filtered.is_empty() {
        let mut known: Vec<String> = validated
            .rules()
            .iter()
            .map(|r| HomeSlug::of(r.home()).as_str().to_owned())
            .collect();
        known.sort();
        known.dedup();
        return Err(CliError::UnknownHome {
            requested: slug.to_owned(),
            known,
        });
    }
    Ok(filtered)
}

/// Restrict a validated library to the rules that serve `audience`, or fail
/// loudly if a requested scope is one no rule declares. `build` and `verify`
/// share this for the same reason they share [`restrict_to_home`] and
/// [`emit_selected`]: two implementations of "what is in scope" would
/// eventually disagree, and the gate would be checking a different set from the
/// one that was written.
///
/// **An empty `audience` narrows nothing**, and every unscoped rule survives
/// every audience — the safety default, held in [`Rule::serves`] rather than
/// here, so no caller can reimplement it differently.
fn restrict_to_scopes(
    validated: &Library<Validated>,
    audience: &[String],
) -> Result<Library<Validated>, CliError> {
    if audience.is_empty() {
        return Ok(validated.filter(|_| true));
    }
    // Parse at the perimeter: `--scope Rust` is rejected here as a malformed
    // scope, before anything is compared, so nothing downstream matches strings.
    let requested: Vec<ScopeTag> = audience
        .iter()
        .map(|s| ScopeTag::parse(s.as_str()).map_err(CliError::Scope))
        .collect::<Result<Vec<_>, _>>()?;

    let mut known: Vec<String> = validated
        .rules()
        .iter()
        .flat_map(|r| r.applies_to())
        .map(|s| s.as_str().to_owned())
        .collect();
    known.sort();
    known.dedup();

    if let Some(unknown) = requested
        .iter()
        .find(|s| !known.iter().any(|k| k == s.as_str()))
    {
        return Err(CliError::UnknownScope {
            requested: unknown.as_str().to_owned(),
            known,
        });
    }
    Ok(validated.filter(|r| r.serves(&requested)))
}

/// `build`: load, validate, emit each unique target, and write under `out`.
fn build(
    rules: &Path,
    out: &Path,
    targets: &[Target],
    home: Option<&str>,
    scope: &[String],
    layer: &[RulesLayer],
    form: RulesForm,
) -> Result<(), CliError> {
    let validated = restrict_to_home(&fsio::load_rules(rules)?.validate()?, home)?;
    let validated = restrict_to_scopes(&validated, scope)?;
    let files = emit_selected(&validated, targets, layer, form);
    refuse_an_empty_rules_layer(targets, home, layer, &files)?;
    let written = fsio::write_all(out, &files)?;
    outln!("wrote {written} file(s) under {}", out.display());
    Ok(())
}

/// `verify`: load, validate, emit the same set `build` would, and compare it to
/// what is on disk under `out`. Writes nothing. Exits `FAILURE` if any generated
/// file drifted (missing, hand-edited, stale, or shadowed by an unversioned
/// file), so CI fails when the committed tree is out of sync with the rules.
fn verify(
    rules: &Path,
    out: &Path,
    targets: &[Target],
    home: Option<&str>,
    scope: &[String],
    layer: &[RulesLayer],
    form: RulesForm,
) -> Result<ExitCode, CliError> {
    let validated = restrict_to_home(&fsio::load_rules(rules)?.validate()?, home)?;
    let validated = restrict_to_scopes(&validated, scope)?;
    let files = emit_selected(&validated, targets, layer, form);
    refuse_an_empty_rules_layer(targets, home, layer, &files)?;
    let reports = fsio::verify_all(out, &files)?;

    let drifted: Vec<_> = reports.iter().filter(|r| !r.status().is_clean()).collect();
    if drifted.is_empty() {
        outln!("ok: {} generated file(s) up to date", reports.len());
        return Ok(ExitCode::SUCCESS);
    }
    for report in &drifted {
        outln!("{}: {}", report.path().as_str(), report.status());
    }
    outln!(
        "{} of {} generated file(s) drifted",
        drifted.len(),
        reports.len()
    );
    Ok(ExitCode::FAILURE)
}

/// `adopt`: convert one cached rule into a deliberate fork, and write it back.
///
/// The only command that writes a rule file, and it goes through
/// [`EditableRule`] exactly as any future write path will have to: the adopted
/// rule is editable *because* adoption made it so, and the witness is minted
/// from that fact rather than assumed.
///
/// Four refusals, each naming what to do instead: the tag is malformed, no rule
/// carries it, the rule is not a cache (`AdoptError` says whether it is already
/// local or already adopted), or the date is not a date. The library is loaded
/// and validated first, so adoption cannot run against a corpus that does not
/// parse.
/// The arguments of `relearn new`, as one struct.
///
/// Seventeen of them, which `clippy::too_many_arguments` would reject and which
/// would be a genuine hazard as a positional list: `title`, `error_class`,
/// `home`, `on`, `origin`, `incident` and `body` are all `&str`, so a swapped
/// pair compiles and produces a rule whose body is its title. Naming every
/// field at the one call site is what makes the swap visible, and it is the
/// same reasoning `[R:typestate-builder-for-required-fields]` records for a
/// required-arguments struct over a long parameter list.
struct NewRule<'a> {
    rules: &'a Path,
    tag: &'a str,
    title: &'a str,
    error_class: &'a str,
    home: &'a str,
    on: &'a str,
    origin: &'a str,
    source: Option<&'a str>,
    approved_by: Option<&'a str>,
    approval_control: Option<&'a str>,
    approved_on: Option<&'a str>,
    incident: Option<&'a str>,
    incident_file: Option<&'a Path>,
    body: Option<&'a str>,
    body_file: Option<&'a Path>,
    scope: &'a [String],
    dry_run: bool,
}

/// Parse the `--home` argument: `global`, `domain=<name>`, `org=<name>` or
/// `project=<path>`.
///
/// Exhaustive over the four kinds with no catch-all, so a fifth `Home` variant
/// cannot be silently unauthorable — it becomes a compile error here, which is
/// the only place that would otherwise notice.
fn parse_home_spec(spec: &str) -> Result<Home, CliError> {
    let unknown = || CliError::UnknownHomeSpec {
        requested: spec.to_owned(),
    };
    match spec.split_once('=') {
        None if spec.trim() == "global" => Ok(Home::global()),
        None => Err(unknown()),
        Some(("domain", name)) => Home::domain(name).map_err(CliError::HomeText),
        Some(("org", name)) => Home::org(name).map_err(CliError::HomeText),
        Some(("project", path)) => Home::project(path).map_err(CliError::HomeText),
        Some(_) => Err(unknown()),
    }
}

/// Read one of the two prose fields from a literal or a file, refusing the
/// neither case.
///
/// `clap`'s `conflicts_with` already refuses *both*, so only the empty case
/// reaches here — and it is refused rather than defaulted, because a rule whose
/// body or incident defaulted to a placeholder is the silently-wrong rule this
/// tool exists to prevent.
fn prose(
    field: &'static str,
    literal: Option<&str>,
    file: Option<&Path>,
) -> Result<String, CliError> {
    let text = match (literal, file) {
        (Some(text), _) => text.to_owned(),
        (None, Some(path)) => {
            std::fs::read_to_string(path).map_err(|source| CliError::ReadProse {
                field,
                path: path.to_path_buf(),
                source,
            })?
        }
        (None, None) => return Err(CliError::MissingProse { field }),
    };
    // A file saved on Windows ends its lines in CRLF. The parser reads a rule's
    // lines without the CR, so one written here would not read back the same.
    Ok(text.replace("\r\n", "\n"))
}

/// Author a new rule file: parse every field at this perimeter, assemble the
/// `Rule`, and write it through the same guarded path `adopt` uses.
///
/// **Nothing here is a new way to write a rule file.** The witness is minted the
/// same way, the clobber refusal is the same one, and the document is rendered
/// by the same serializer — so a rule this command produces is byte-identical to
/// the same rule typed by hand, and `check` is the arbiter of both.
fn new_rule(args: NewRule<'_>) -> Result<(), CliError> {
    let tag = RuleTag::parse(args.tag).map_err(CliError::Tag)?;
    let title = Title::parse(args.title).map_err(CliError::Text)?;
    let error_class = ErrorClass::parse(args.error_class).map_err(CliError::Text)?;
    let home = parse_home_spec(args.home)?;
    let created = Date::parse(args.on).map_err(|source| CliError::FieldDate {
        field: "on",
        source,
    })?;

    // The approval is assembled before `Origin::parse` so each of its own
    // fields reports its own error, exactly as the rule parser does — and so
    // that a mandate missing one of the three is refused here rather than
    // producing an origin with a half-built signature.
    let approval = match (args.approved_by, args.approval_control, args.approved_on) {
        (None, None, None) => None,
        (Some(by), Some(control), Some(on)) => Some(Approval::new(
            Approver::parse(by).map_err(CliError::Text)?,
            Date::parse(on).map_err(|source| CliError::FieldDate {
                field: "approved-on",
                source,
            })?,
            ControlRef::parse(control).map_err(CliError::Text)?,
        )),
        _ => return Err(CliError::PartialApproval),
    };
    let source = args
        .source
        .map(SourceArtefact::parse)
        .transpose()
        .map_err(CliError::Text)?;
    let origin = Origin::parse(args.origin, approval, source).map_err(CliError::Origin)?;

    let incident = Incident::parse(prose("incident", args.incident, args.incident_file)?)
        .map_err(CliError::Text)?;
    let body = Body::parse(prose("body", args.body, args.body_file)?).map_err(CliError::Text)?;

    let mut applies_to = Vec::new();
    for s in args.scope {
        let parsed = ScopeTag::parse(s).map_err(CliError::Scope)?;
        if applies_to.contains(&parsed) {
            return Err(CliError::DuplicateScope {
                scope: parsed.as_str().to_owned(),
            });
        }
        applies_to.push(parsed);
    }

    let rule = Rule::new(
        tag,
        title,
        error_class,
        home,
        created,
        origin,
        // Always active. A rule graduated or atticked on the day it was written
        // is not a rule anyone learned anything from.
        Status::active(),
        incident,
        body,
        Vec::new(),
        applies_to,
        Authority::local(),
        None,
        Vec::new(),
    );

    let document = to_document(&rule);
    if args.dry_run {
        out!("{document}");
        return Ok(());
    }

    // **`new` creates; it never replaces**, and this is the half that
    // `fsio::write_rule` deliberately does not hold. That guard refuses a target
    // occupied by a *different* rule and permits overwriting the *same* one —
    // which is exactly right for `adopt`, whose whole job is rewriting an
    // existing rule's authority in place, and exactly wrong here: replacing a
    // rule discards its incident, its recurrences and its body, which is a
    // correction lost. The two commands want different answers to "may I write
    // over this?", so the second question is asked here rather than by widening
    // the shared guard and breaking `adopt`.
    //
    // Found through the binary and not by the unit tests, which had only
    // exercised the foreign-file case — `[R:verify-through-production-path]`.
    let target = fsio::rule_path(args.rules, rule.tag());
    if target.exists() {
        return Err(CliError::RuleExists {
            tag: rule.tag().as_str().to_owned(),
            path: target,
        });
    }

    let editable = EditableRule::of(&rule).map_err(CliError::NotEditable)?;
    // A project's first rule has no folder to go in yet. It is made here, as
    // `pull` makes it, and only once every field has been accepted, so a refused
    // command and a dry run leave nothing behind.
    std::fs::create_dir_all(args.rules).map_err(|source| CliError::ContributionWrite {
        path: args.rules.to_path_buf(),
        source,
    })?;
    let path = fsio::write_rule(args.rules, &editable)?;
    outln!(
        "wrote {} — run `relearn check` before you trust it",
        path.display()
    );
    Ok(())
}

fn adopt(rules: &Path, tag: &str, on: &str) -> Result<(), CliError> {
    let tag = RuleTag::parse(tag).map_err(CliError::Tag)?;
    let on = Date::parse(on).map_err(CliError::AdoptDate)?;

    // `into_rules` rather than a borrow: the rewritten rule is owned outright,
    // so no field is cloned and the original cannot be used by accident.
    let rule = fsio::load_rules(rules)?
        .validate()?
        .into_rules()
        .into_iter()
        .find(|r| r.tag() == &tag)
        .ok_or_else(|| CliError::NoSuchRule {
            requested: tag.as_str().to_owned(),
        })?;

    let adopted = rule.authority().adopt(on).map_err(CliError::Adopt)?;
    let adopted = rule.with_authority(adopted);

    let editable = EditableRule::of(&adopted).map_err(CliError::NotEditable)?;
    let path = fsio::write_rule(rules, &editable)?;
    outln!(
        "adopted {} — a local fork now, recorded in {}",
        tag.as_str(),
        path.display()
    );
    Ok(())
}

/// `pull`: take a copy of an upstream rule into this install, as a cache.
///
/// **The receiving half, and the only thing that creates a cache.** Order is
/// deliberate, as in `contribute`: the upstream corpus is loaded and validated
/// first — a shared drive full of rules that do not parse is a broken corpus and
/// says so, rather than yielding one rule and hiding the rest — then the witness
/// is minted, which is where all four refusals live, and only then is anything
/// printed. Nothing is written without `--confirm`.
///
/// The local library is loaded to answer one question: *is this tag already
/// here, and what is it?* That is what separates refreshing a cache from
/// clobbering your own rule, and `PulledRule::of` is what decides it.
fn pull(
    rules: &Path,
    upstream: &Path,
    tag: &str,
    from: &str,
    on: &str,
    confirm: bool,
) -> Result<ExitCode, CliError> {
    let tag = RuleTag::parse(tag).map_err(CliError::Tag)?;
    let from = SourceId::parse(from).map_err(CliError::Source)?;
    let on = Date::parse(on).map_err(CliError::AdoptDate)?;

    let corpus = fsio::load_rules(&upstream.join("rules"))?.validate()?;
    let upstream_rule = corpus
        .rules()
        .iter()
        .find(|r| r.tag() == &tag)
        .ok_or_else(|| CliError::NoSuchRule {
            requested: tag.as_str().to_owned(),
        })?;

    // A rules directory that does not exist yet is an empty library, not an
    // error: pulling is a reasonable first thing to do in a fresh install.
    let held = if rules.exists() {
        fsio::load_rules(rules)?.validate()?.into_rules()
    } else {
        Vec::new()
    };
    let existing = held.iter().find(|r| r.tag() == &tag);

    let pulled =
        PulledRule::of(upstream_rule, existing, from, on).map_err(CliError::NotPullable)?;

    outln!("{}", to_document(pulled.rule()));
    outln!(
        "This is exactly what would land in {}, as a cache: it will compile into your \
         instruction layer like your own rules, and the write path will refuse to let you \
         edit it. `adopt` is how you take a deliberate fork instead.",
        rules.display()
    );

    if !confirm {
        outln!("Nothing written. Re-run with --confirm to write it.");
        return Ok(ExitCode::SUCCESS);
    }

    std::fs::create_dir_all(rules).map_err(|source| CliError::ContributionWrite {
        path: rules.to_path_buf(),
        source,
    })?;
    let path = fsio::write_cache(rules, &pulled)?;
    // The revision is read back off the witness rather than off the upstream
    // rule: what the reader wants to know is what the cache now records, which
    // is the number `cache-behind` will compare against from here on.
    let held = match pulled.rule().authority() {
        Authority::Cached { from, version, .. } => {
            format!("{} at revision {version}", from.as_str())
        }
        other => unreachable!("a pull mints a cache, not {other:?}"),
    };
    outln!(
        "pulled {} from {held} — written to {}",
        tag.as_str(),
        path.display()
    );
    Ok(ExitCode::SUCCESS)
}

/// `pull --all`: work out what the whole shared corpus would change here, print
/// it, and act only on `--confirm`.
///
/// **The status check to run before starting work is this command without
/// `--confirm`.** It prints what would be taken, what refreshed, what dropped,
/// and — the part that makes it a report rather than a teaser — everything left
/// alone with the reason. A bulk operation is exactly where a silent omission
/// hides, so the plan accounts for both corpora in full.
fn pull_all(
    rules: &Path,
    upstream: &Path,
    scope: &[String],
    from: &str,
    on: &str,
    prune: bool,
    confirm: bool,
) -> Result<ExitCode, CliError> {
    let from = SourceId::parse(from).map_err(CliError::Source)?;
    let on = Date::parse(on).map_err(CliError::AdoptDate)?;
    let audience: Vec<ScopeTag> = scope
        .iter()
        .map(|s| ScopeTag::parse(s.as_str()).map_err(CliError::Scope))
        .collect::<Result<Vec<_>, _>>()?;

    let corpus = fsio::load_rules(&upstream.join("rules"))?.validate()?;
    let held = if rules.exists() {
        fsio::load_rules(rules)?.validate()?
    } else {
        Library::new().validate()?
    };

    let prune = if prune { Prune::Drop } else { Prune::Keep };
    let plan = Plan::of(&held, &corpus, from, on, &audience, prune);

    for pulled in plan.take() {
        outln!("take     {}", pulled.rule().tag().as_str());
    }
    for pulled in plan.refresh() {
        let to = pulled
            .rule()
            .authority()
            .version()
            .map_or_else(String::new, |v| format!(" → revision {v}"));
        outln!("refresh  {}{to}", pulled.rule().tag().as_str());
    }
    for cache in plan.drop() {
        outln!("drop     {} ({})", cache.tag().as_str(), cache.why());
    }
    // Printed last and always: what a bulk command did **not** do is the half a
    // reader cannot reconstruct, and the half that is silent by default.
    for (tag, why) in plan.skipped() {
        outln!("keep     {} ({})", tag.as_str(), why.as_str());
    }
    outln!(
        "\n{} to take, {} to refresh, {} to drop, {} left alone.",
        plan.take().len(),
        plan.refresh().len(),
        plan.drop().len(),
        plan.skipped().len()
    );
    if prune == Prune::Keep && plan.drop().is_empty() {
        outln!("Nothing is removed without --prune.");
    }
    // **The one action here with no inverse, said before it is taken.** A cache
    // dropped because upstream *retired* the rule cannot be pulled again —
    // `pull` refuses a retired rule, which is what "retired" means — where one
    // dropped for being gone returns if it comes back.
    let irreversible = plan
        .drop()
        .iter()
        .filter(|cache| cache.unwanted() == Unwanted::RetiredUpstream)
        .count();
    if irreversible > 0 {
        outln!(
            "{irreversible} of these were retired upstream: dropping one cannot be undone by \
             pulling again, because a retired rule is refused. `adopt` first if you hold \
             evidence upstream does not."
        );
    }

    if plan.is_empty() {
        outln!("Nothing to do.");
        return Ok(ExitCode::SUCCESS);
    }
    if !confirm {
        outln!("Nothing written. Re-run with --confirm to apply this.");
        return Ok(ExitCode::SUCCESS);
    }

    std::fs::create_dir_all(rules).map_err(|source| CliError::ContributionWrite {
        path: rules.to_path_buf(),
        source,
    })?;
    for pulled in plan.take().iter().chain(plan.refresh()) {
        let path = fsio::write_cache(rules, pulled)?;
        outln!("wrote   {}", path.display());
    }
    for cache in plan.drop() {
        let path = fsio::remove_cache(rules, cache)?;
        outln!("removed {}", path.display());
    }
    Ok(ExitCode::SUCCESS)
}

/// Every path a listing of `dir` gave. An entry it could not give stops the
/// caller: skipped, it would look like a file that is not there.
fn listed(
    dir: &Path,
    entries: impl Iterator<Item = std::io::Result<PathBuf>>,
) -> Result<Vec<PathBuf>, CliError> {
    entries
        .collect::<Result<Vec<_>, _>>()
        .map_err(|source| CliError::ContributionWrite {
            path: dir.to_path_buf(),
            source,
        })
}

/// What a shared corpus carries, as far as it could be read.
#[derive(Default)]
struct PublishedTags {
    tags: Vec<RuleTag>,
    /// Rule files that could not be read, and why. The tags they hold are not
    /// known, so whoever reads `tags` has to say so.
    unread: Vec<(PathBuf, std::io::Error)>,
}

/// Every tag the shared corpus already carries, and every file that hid its own.
///
/// A destination that does not exist yet carries nothing, and a file in it that
/// does not parse carries nothing either — a corpus half of which is unreadable
/// is a broken corpus, but that is the *subscriber's* problem to be told about,
/// not a reason to refuse somebody's publication. A file that cannot be read is
/// not a reason either, and the publisher is told of it.
fn published_tags(out: &Path) -> Result<PublishedTags, CliError> {
    let entries = match std::fs::read_dir(out) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PublishedTags::default());
        }
        Err(source) => {
            return Err(CliError::ContributionWrite {
                path: out.to_path_buf(),
                source,
            });
        }
    };
    let mut published = PublishedTags::default();
    let mut paths = listed(out, entries.map(|entry| entry.map(|e| e.path())))?;
    paths.retain(|path| {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    });
    paths.sort();
    for path in paths {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                if let Ok(rule) = crate::rule::parse_document(&text) {
                    published.tags.push(rule.tag().clone()); // allow:clone: the caller owns the tag list, which outlives every document it was parsed from
                }
            }
            Err(source) => published.unread.push((path, source)),
        }
    }
    Ok(published)
}

/// The revision the shared corpus already publishes for `tag`, if it holds it.
///
/// **Reads one file and asks one question.** A destination that holds nothing
/// for this tag publishes nothing, and so does one holding a file that does not
/// parse or parses to a different tag — the second is somebody else's file, and
/// refusing it is the write guard's job rather than this one's. An existing rule
/// with no revision also answers `None`: it was published before revisions were
/// required, so any revision supersedes it.
fn published_revision(out: &Path, tag: &RuleTag) -> Result<Option<Version>, CliError> {
    let path = out.join(format!("{}.md", tag.body()));
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(CliError::ContributionWrite { path, source }),
    };
    let Ok(published) = crate::rule::parse_document(&text) else {
        return Ok(None);
    };
    if published.tag() != tag {
        return Ok(None);
    }
    Ok(published.authority().version())
}

/// `contribute`: show exactly what would leave, and write it only on `--confirm`.
///
/// Order matters and is deliberate. The projection is built first, so the four
/// structural refusals (withheld home, no published incident, a cache, a
/// mandate) happen before anything is read or printed. Then the matcher runs
/// over the **published** incident and the body — the two fields a contributor
/// writes — and a hit stops everything, reporting a location and a length and
/// never the term (`[R:report-the-hit-not-the-match]`). Only then is the
/// document printed, and only with `--confirm` is it written.
///
/// **Writes a file. Transmits nothing.** Publication is a person running `git`,
/// which is why §9's aggregate is a repository rather than a service, and
/// `tests/solo_mode.rs` is what keeps that true.
fn contribute(
    rules: &Path,
    tag: &str,
    terms: &Path,
    version: Version,
    out: &Path,
    confirm: bool,
) -> Result<ExitCode, CliError> {
    let tag = RuleTag::parse(tag).map_err(CliError::Tag)?;
    let terms_text =
        std::fs::read_to_string(terms).map_err(|source| CliError::TermsUnreadable {
            path: terms.to_path_buf(),
            source,
        })?;
    let list = TermList::parse(&terms_text).map_err(CliError::Terms)?;

    let library = fsio::load_rules(rules)?.validate()?;
    let rule = library
        .rules()
        .iter()
        .find(|r| r.tag() == &tag)
        .ok_or_else(|| CliError::NoSuchRule {
            requested: tag.as_str().to_owned(),
        })?;

    let contribution = Contribution::of(rule).map_err(CliError::NotContributable)?;

    // Every field a contributor authors, checked before any of them is printed.
    // The list is the contribution's own, not one written out here: a name in
    // the body or the source leaks exactly as far as one in the published
    // incident, and a field added to the format must not be able to reach the
    // drive by being absent from a list at the call site.
    for (field, text) in contribution.authored_texts() {
        if let Some(hit) = list.find(text) {
            return Err(CliError::BannedName {
                field,
                detail: hit.to_string(),
            });
        }
    }

    // **What is already published there decides whether this revision is
    // legal.** The destination is read, never guessed: a republication that
    // does not go forwards makes every cache of this rule read as newer than
    // upstream, and `cache-behind` would never notice because the comparison is
    // exactly what has been corrupted. `contribute` reads its destination for
    // this one question and for nothing else.
    let published = published_revision(out, &tag)?;
    let version = SupersedingVersion::of(version, published).map_err(CliError::NotSuperseding)?;

    // **A second question of the same destination, at no extra cost.** A subset
    // publication of a corpus whose rules cite each other hands every
    // subscriber dangling references, and `lint` makes those fatal at its
    // default threshold — so their first command fails. A warning rather than a
    // refusal: a rule may legitimately cite one whose home never leaves a
    // machine, and refusing would make it permanently unpublishable.
    let carried = published_tags(out)?;
    if !carried.unread.is_empty() {
        outln!(
            "Note: {} file(s) in the destination could not be read, so the tags they hold are \
             not known here:",
            carried.unread.len()
        );
        for (path, source) in &carried.unread {
            outln!("  {}: {source}", path.display());
        }
        outln!();
    }
    let dangling = contribute::dangling_citations(rule, &carried.tags, &library);
    if !dangling.is_empty() {
        outln!(
            "Note: this rule cites {} tag(s) the destination does not carry.",
            dangling.len()
        );
        for (tag, why) in &dangling {
            outln!("  {:<34} {}", tag.as_str(), why.as_str());
        }
        outln!(
            "A subscriber taking this rule will see them as dangling references, and `lint` \
             makes those fatal at its default threshold.\n"
        );
    }

    outln!("{}", contribution.what_would_leave(version));

    if !confirm {
        outln!(
            "Nothing written. {} term(s) checked and none found; the matcher cannot judge \
             whether this text identifies someone without naming them.\n\
             Re-run with --confirm to write it.",
            list.len()
        );
        return Ok(ExitCode::SUCCESS);
    }

    std::fs::create_dir_all(out).map_err(|source| CliError::ContributionWrite {
        path: out.to_path_buf(),
        source,
    })?;
    // Through the guard, like every other rule-file write. From B2 until
    // 2026-09-13 this was a bare `fs::write` with no check at all — publishing
    // over an existing rule destroyed it silently.
    let path = fsio::write_contribution(out, &tag, &contribution.to_document(version))?;
    outln!(
        "written to {} — nothing has been transmitted; publishing it is a pull request you open yourself",
        path.display()
    );
    Ok(ExitCode::SUCCESS)
}

/// `report`: build this install's anonymous recurrence report, show it, and
/// write it into the clone only on `--confirm`.
///
/// **Where the pseudonym comes from is Phase 0.2's decision, implemented here.**
/// It lives in the cloned aggregate repository — `reports/<install-id>.toml` is
/// its own name — so nothing is read from a home directory or an environment
/// variable, and `tests/solo_mode.rs` needs no exemption. A clone that already
/// holds a report supplies the id, which is why `--install` is required only the
/// first time: typed once, a mistyped id is harmless; typed every run, it
/// silently forks one install's history into two and inflates every count it
/// appears in.
fn report(
    rules: &Path,
    aggregate: &Path,
    generated: &str,
    install: Option<&str>,
    confirm: bool,
) -> Result<ExitCode, CliError> {
    let generated = Month::parse(generated).map_err(CliError::ReportMonth)?;
    let reports_dir = aggregate.join("reports");

    let existing = existing_install_id(&reports_dir)?;
    let install = match (existing, install) {
        // The clone remembers. A conflicting `--install` is refused rather than
        // honoured: silently switching pseudonyms is how one install becomes
        // two in the aggregate.
        (Some(found), Some(given)) if found.as_str() != given => {
            return Err(CliError::InstallIdConflict {
                found: found.as_str().to_owned(),
                given: given.to_owned(),
            });
        }
        (Some(found), _) => found,
        (None, Some(given)) => InstallId::parse(given).map_err(CliError::InstallId)?,
        (None, None) => return Err(CliError::NoInstallId),
    };

    let library = fsio::load_rules(rules)?.validate()?;
    let report = Report::of(&library, install, generated);
    let document = report.to_toml();

    outln!("{document}");
    outln!(
        "{} observation(s). Nothing else leaves: no title, no incident, no body, no path, \
         no name, no day-level date.\n\
         The aggregate publishes no count until {} distinct installs have reported it.",
        report.observations().len(),
        K_ANONYMITY_FLOOR
    );

    if !confirm {
        outln!("Nothing written. Re-run with --confirm to write it into the clone.");
        return Ok(ExitCode::SUCCESS);
    }

    std::fs::create_dir_all(&reports_dir).map_err(|source| CliError::ContributionWrite {
        path: reports_dir.clone(), // allow:clone: the error owns the path for its diagnostic, and the write below needs the directory again
        source,
    })?;
    let path = reports_dir.join(format!("{}.toml", report.install().as_str()));
    fsio::replace_file(&path, document.as_bytes()).map_err(|source| {
        CliError::ContributionWrite {
            path: path.clone(), // allow:clone: as above — the success line prints the path the error would have owned
            source,
        }
    })?;
    outln!(
        "written to {} — nothing has been transmitted. Publishing it is a pull request you open, \
         and note that the commit itself records a day-level date even though this file does not.",
        path.display()
    );
    Ok(ExitCode::SUCCESS)
}

/// Every report document in a clone's `reports/` directory, in path order.
///
/// **One reader, two callers** — the `aggregate` recompute and the poke — so
/// the two can never disagree about which files count or what a missing
/// directory means. A clone with no `reports/` yet is an empty list rather than
/// an error: an aggregate nobody has reported into is a real state.
///
/// Sorted, so the same reports always produce the same document: a job that
/// committed a different byte order every run would make every recompute look
/// like a change.
fn read_reports(reports_dir: &Path) -> Result<Vec<String>, CliError> {
    let mut documents: Vec<String> = Vec::new();
    match std::fs::read_dir(reports_dir) {
        Ok(entries) => {
            // A report whose entry cannot be read is a contributor missing from
            // every count, not an absent one.
            let mut paths = listed(reports_dir, entries.map(|entry| entry.map(|e| e.path())))?;
            paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
            paths.sort();
            for path in paths {
                documents.push(std::fs::read_to_string(&path).map_err(|source| {
                    CliError::ContributionWrite {
                        path: path.clone(), // allow:clone: the error owns the path for its diagnostic on the failure path
                        source,
                    }
                })?);
            }
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(CliError::ContributionWrite {
                path: reports_dir.to_path_buf(),
                source,
            });
        }
    }
    Ok(documents)
}

/// The pseudonym already in the clone, if there is one.
///
/// A report file's **name** is the id, which is why it can be recovered without
/// parsing the file: `reports/7f3c9a1e.toml`. More than one is an error rather
/// than a guess — two pseudonyms in one clone means two installs sharing it, and
/// picking one would attribute this install's recurrences to the other.
fn existing_install_id(reports_dir: &Path) -> Result<Option<InstallId>, CliError> {
    let entries = match std::fs::read_dir(reports_dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(CliError::ContributionWrite {
                path: reports_dir.to_path_buf(),
                source,
            });
        }
    };

    let mut found: Vec<InstallId> = Vec::new();
    // An unread entry could be this install's own name, and a run that missed it
    // would give the install a second one.
    for path in listed(reports_dir, entries.map(|entry| entry.map(|e| e.path())))? {
        if path.extension().is_some_and(|e| e == "toml")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && let Ok(id) = InstallId::parse(stem)
        {
            found.push(id);
        }
    }
    found.sort();
    found.dedup();

    match found.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(only.clone())), // allow:clone: the caller owns the id for the life of the command; the vector is dropped here
        several => Err(CliError::SeveralInstallIds {
            count: several.len(),
        }),
    }
}

/// `aggregate`: recompute from the reports in a clone, show the result, and
/// write it only on `--confirm`.
///
/// **Reads the clone and nothing else.** There is no fetch here and there must
/// never be one: reports arrive as pull requests, which is what makes
/// publication deliberate by construction and every byte that ever crossed
/// auditable in public history. `tests/solo_mode.rs` is what keeps the "for
/// convenience" version from appearing later.
///
/// A clone with no `reports/` directory is an empty aggregate rather than an
/// error — an aggregate nobody has reported into is a real state, and it still
/// carries its confounds, which is exactly when they matter most.
fn aggregate(clone: &Path, generated: &str, confirm: bool) -> Result<ExitCode, CliError> {
    let generated = Month::parse(generated).map_err(CliError::ReportMonth)?;
    let documents = read_reports(&clone.join("reports"))?;

    let aggregate =
        Aggregate::of(documents.iter().map(String::as_str)).map_err(CliError::Aggregate)?;
    let document = aggregate.to_toml(generated);
    outln!("{document}");
    outln!(
        "{} rule(s) published from {} install(s); {} withheld below the floor of {}.",
        aggregate.rows().len(),
        aggregate.installs(),
        aggregate.suppressed(),
        K_ANONYMITY_FLOOR
    );

    if !confirm {
        outln!("Nothing written. Re-run with --confirm to write aggregate.toml into the clone.");
        return Ok(ExitCode::SUCCESS);
    }

    let path = clone.join("aggregate.toml");
    fsio::replace_file(&path, document.as_bytes()).map_err(|source| {
        CliError::ContributionWrite {
            path: path.clone(), // allow:clone: as above — the success line prints the path the error would have owned
            source,
        }
    })?;
    outln!("written to {}", path.display());
    Ok(ExitCode::SUCCESS)
}

/// `list`: print each rule as `tag  [home-slug]  title`, optionally filtered.
///
/// Deliberately **not** using [`restrict_to_scopes`]: an audience no rule
/// declares prints nothing here rather than failing, mirroring `list --home`.
/// Printing nothing *is* an answer for a listing; for a build or a gate it is
/// not, which is why the two treat the same input differently. A malformed
/// `--scope` is still a parse error — the perimeter binds everywhere.
/// The TSV header. Emitted with a leading `#` so a consumer can skip it with
/// one test, and naming every column so a field is found by name rather than by
/// position — a column added later then costs nobody a silently shifted `cut`.
const LIST_TSV_COLUMNS: &str =
    "#tag\thome\tcreated\torigin\tstatus\tcontrols\trecurrences\tlast_recurrence";

/// The `status` word and the controls that hold the class, for one rule.
///
/// Exhaustive over [`Status`] with no catch-all, so a new variant cannot compile
/// until it has decided what it tells a reviewer. `controls` is empty exactly
/// when no control is named — `Active` has none and `Attic` is withdrawn rather
/// than enforced — and `Partial` reports the controls it *does* have without
/// claiming the whole class, which is the distinction the variant exists for.
fn status_columns(status: &Status) -> (&'static str, String) {
    match status {
        Status::Active => ("active", String::new()),
        Status::Partial { by, .. } => ("partial", by.to_string()),
        Status::Graduated { to, .. } => ("graduated", to.to_string()),
        Status::Attic { .. } => ("attic", String::new()),
    }
}

/// One rule as a tab-separated record, in the column order the header declares.
///
/// A pure function of the rule, so the format is testable without capturing
/// stdout — the reason this is not inlined in the print loop. Every free-ish
/// field goes through [`tsv_field`], so a value that would invent a column or a
/// row is refused rather than written.
fn tsv_row(rule: &Rule, slug: &HomeSlug) -> Result<String, CliError> {
    let (status, controls) = status_columns(rule.status());
    // The LATEST recurrence, not the first. "Has this rule bitten since it was
    // written, and how recently" is the question a review asks, and the maximum
    // is the only answer to it; the first would go stale the moment a rule
    // recurred twice, while still looking like a date somebody checked.
    let last = rule
        .recurrences()
        .iter()
        .map(Recurrence::date)
        .max()
        .map_or_else(String::new, |d| d.to_string());
    let tag = rule.tag();
    Ok(format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        tsv_field(tag, "tag", tag.as_str())?,
        tsv_field(tag, "home", slug.as_str())?,
        rule.created(),
        rule.origin().kind_word(),
        status,
        tsv_field(tag, "controls", &controls)?,
        rule.recurrences().len(),
        last,
    ))
}

fn list(
    rules: &Path,
    home: Option<&str>,
    scope: &[String],
    format: ListFormat,
) -> Result<(), CliError> {
    let validated = fsio::load_rules(rules)?.validate()?;
    let audience: Vec<ScopeTag> = scope
        .iter()
        .map(|s| ScopeTag::parse(s.as_str()).map_err(CliError::Scope))
        .collect::<Result<Vec<_>, _>>()?;

    // The header is printed before the filter, so an empty result is still a
    // well-formed table. A consumer that reads zero rows then learns "no rule
    // matched" rather than "the command produced nothing", which are different
    // facts and only one of them is a bug.
    if format == ListFormat::Tsv {
        outln!("{LIST_TSV_COLUMNS}");
    }

    for rule in validated.rules() {
        let slug = HomeSlug::of(rule.home());
        if home.is_some_and(|filter| filter != slug.as_str()) {
            continue;
        }
        if !rule.serves(&audience) {
            continue;
        }
        match format {
            ListFormat::Lines => outln!(
                "{}  [{}]  {}",
                rule.tag().as_str(),
                slug.as_str(),
                rule.title().as_str()
            ),
            ListFormat::Tsv => outln!("{}", tsv_row(rule, &slug)?),
        }
    }
    Ok(())
}

/// `lint`: load, validate, and report advisory findings. Writes nothing; exits
/// non-zero if any finding is reported so CI can catch a regression, but never
/// treats a finding as an error (findings are input to a human decision).
fn lint_rules(
    rules: &Path,
    deny: DenyLevel,
    upstream: Option<&Path>,
    triggers: &[String],
    cap: Option<usize>,
    map_path: &Path,
) -> Result<ExitCode, CliError> {
    // Both argument checks happen **before** any work, so a mistyped flag
    // fails on the flag rather than after a full lint has printed — the same
    // reason `build` rejects an unknown scope before it writes anything.
    //
    // A poke flag with no clone to read is a flag that does nothing, and a
    // silently inert flag reads as a feature that ran. Refused rather than
    // ignored, for the same reason a dropped field is a parse error.
    if upstream.is_none() && (!triggers.is_empty() || cap.is_some()) {
        return Err(CliError::PokeWithoutUpstream);
    }
    let enabled: Vec<Trigger> = if triggers.is_empty() {
        Trigger::defaults()
    } else {
        // Naming any trigger **replaces** the default set rather than adding to
        // it, so one flag says exactly what will fire.
        triggers
            .iter()
            .map(|t| Trigger::parse(t).map_err(CliError::PokeTrigger))
            .collect::<Result<Vec<_>, _>>()?
    };
    let cap = cap.map_or(BroadcastCap::DEFAULT, BroadcastCap::new);

    let validated = fsio::load_rules(rules)?.validate()?;
    let map = if map_path.is_file() {
        Some(fsio::read_control_map(map_path)?)
    } else {
        None
    };
    let mut findings = lint::lint(&validated);
    findings.extend(lint::unplaced_hooks(&validated, map.as_ref()));
    findings.extend(lint::writing(&validated));
    findings.sort_by_key(|finding| std::cmp::Reverse(finding.severity()));
    let t = lint::tally(&validated);
    let summary = format!(
        // The mandated count is printed **only when there is one**, and that is
        // not cosmetic: "0 mandated" on every line of every run is the kind of
        // permanently-zero column a reader learns to skip, and this number is
        // worth reading precisely when it is not zero — it is the size of the
        // hold-out that the two figures before it exclude.
        "{} rule(s): {} recurred, {} inert (codified and never fired){}",
        t.total(),
        t.recurred(),
        t.inert(),
        if t.mandated() == 0 {
            String::new()
        } else {
            format!(
                "; {} mandated, held out of both over {} evidential rule(s)",
                t.mandated(),
                t.evidential()
            )
        }
    );
    // Every finding is printed, whatever the threshold. `--deny` decides what
    // is *fatal*, never what is visible: a finding suppressed from the output
    // would be a check whose verdict never reaches the reader, which is the
    // failure `[R:verdict-survives-the-channel]` names.
    if findings.is_empty() {
        outln!("ok: no lint findings");
    }
    for finding in &findings {
        outln!("{}: {finding}", finding.severity().label());
    }
    // Findings below the threshold inform but do not fail the run. The default
    // threshold is `Warning`, so the out-of-the-box behaviour is unchanged.
    let actionable = findings
        .iter()
        .filter(|f| f.severity() >= deny.threshold())
        .count();
    // The two-number summary: the recurrence count alone is gameable through
    // under-reporting, so it is never shown without its counter (P5).
    outln!("{summary}");
    if !findings.is_empty() {
        // The threshold is named in the summary so a reader of a green log can
        // see *why* a printed warning did not fail the run, rather than having
        // to know the flag's default to interpret the outcome.
        outln!(
            "{} finding(s), {actionable} fatal at --deny {}",
            findings.len(),
            deny.threshold().label()
        );
    }

    // **After the verdict, and unable to change it.** The exit code below is
    // computed from findings alone; nothing a clone contains can reach it.
    if let Some(clone) = upstream {
        print_pokes(clone, &validated, &enabled, cap)?;
    }

    if actionable > 0 {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

/// Read the clone, work out what the corpus has to say, and print it.
///
/// **The only place `lint` reads anything but its own rules.** Failures here
/// are failures of the *read* — a clone that is not one, a rule file upstream
/// that does not parse, a report that does not — and they are errors rather
/// than warnings for the reason every read in this tool is: a poke silently
/// missing because half the clone could not be parsed is worse than no poke.
fn print_pokes(
    clone: &Path,
    local: &Library<Validated>,
    enabled: &[Trigger],
    cap: BroadcastCap,
) -> Result<(), CliError> {
    let upstream = load_upstream_rules(&clone.join("rules"))?;
    // Recomputed from the reports rather than read from a committed
    // `aggregate.toml`: nothing verifies that a published aggregate matches the
    // reports beside it, and the recompute needs no second parser to drift.
    let reports = read_reports(&clone.join("reports"))?;
    let aggregate =
        Aggregate::of(reports.iter().map(String::as_str)).map_err(CliError::Aggregate)?;

    let pokes = poke::pokes(local, &upstream, &aggregate, enabled, cap);
    if pokes.is_empty() {
        return Ok(());
    }
    for p in pokes.shown() {
        let reach = match p.reach() {
            Reach::Reactive => "reactive",
            Reach::Broadcast => "broadcast",
        };
        outln!("poke [{reach}]: {p}");
    }
    if pokes.withheld() > 0 {
        // The cap publishes what it held back, for the same reason the
        // aggregate publishes its suppressed count: a throttled run must not
        // read as a quiet one.
        outln!(
            "{} more broadcast poke(s) withheld by --poke-cap {}",
            pokes.withheld(),
            pokes.cap().get()
        );
    }
    outln!("Pokes are news, not findings: none of them changed the exit code above.");
    Ok(())
}

/// The upstream corpus in a clone. A clone with no `rules/` yet is an **empty**
/// corpus rather than an error — an aggregate repository nobody has contributed
/// to is a real state, and the same forgiveness `aggregate` already shows a
/// missing `reports/`.
fn load_upstream_rules(dir: &Path) -> Result<Library<Validated>, CliError> {
    if !dir.exists() {
        return Ok(Library::new().validate()?);
    }
    Ok(fsio::load_rules(dir)?.validate()?)
}

/// Print an error and its source chain to stderr.
fn report_error(err: &CliError) {
    let mut shown = err.to_string();
    eprintln!("error: {shown}");
    let mut source = std::error::Error::source(err);
    while let Some(cause) = source {
        // Most messages here already end with their cause; it is said once.
        let text = cause.to_string();
        if !shown.contains(&text) {
            eprintln!("  caused by: {text}");
            shown = text;
        }
        source = cause.source();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_doc(tag: &str, home_toml: &str, title: &str) -> String {
        format!(
            "+++\n\
             tag = \"{tag}\"\n\
             title = \"{title}\"\n\
             error_class = \"e\"\n\
             home = {home_toml}\n\
             created = \"2026-01-01\"\n\
             origin = \"mined\"\n\
             status = {{ kind = \"active\" }}\n\
             incident = \"i\"\n\
             +++\n\n\
             Body of {tag}.\n"
        )
    }

    fn write_rule(dir: &Path, file: &str, contents: &str) {
        std::fs::write(dir.join(file), contents).expect("write rule file");
    }

    /// A rule document carrying an `applies_to` array.
    fn scoped_rule_doc(tag: &str, home_toml: &str, title: &str, scopes: &[&str]) -> String {
        let list: Vec<String> = scopes.iter().map(|s| format!("\"{s}\"")).collect();
        rule_doc(tag, home_toml, title).replace(
            "incident = \"i\"\n",
            &format!("incident = \"i\"\napplies_to = [{}]\n", list.join(", ")),
        )
    }

    /// A rules directory holding one unscoped rule and one scoped to `rust`.
    fn mixed_rules_dir() -> tempfile::TempDir {
        let rules = tempfile::tempdir().expect("rules tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );
        write_rule(
            rules.path(),
            "s.md",
            &scoped_rule_doc(
                "R:s",
                "{ kind = \"domain\", name = \"rust\" }",
                "Scoped rule",
                &["rust"],
            ),
        );
        rules
    }

    /// The four-row table at the CLI surface. Asserted on the emitted
    /// `AGENTS.md`, which carries every rule in one file, so "was this rule
    /// emitted" is a substring question with no per-target confounds.
    #[test]
    fn build_scope_withholds_only_scoped_rules_that_do_not_match() {
        let rules = mixed_rules_dir();

        for (audience, scoped_expected) in [
            (Vec::new(), true),
            (vec!["rust".to_owned()], true),
            (vec!["java".to_owned()], false),
            (vec!["rust".to_owned(), "java".to_owned()], true),
        ] {
            let out = tempfile::tempdir().expect("out tempdir");
            // `java` is declared by no rule, so on its own it would be a loud
            // error; the row is exercised by declaring it on a third rule.
            write_rule(
                rules.path(),
                "j.md",
                &scoped_rule_doc(
                    "R:j",
                    "{ kind = \"domain\", name = \"rust\" }",
                    "Java rule",
                    &["java"],
                ),
            );
            build(
                rules.path(),
                out.path(),
                &[Target::Agents],
                None,
                &audience,
                &[],
                RulesForm::Full,
            )
            .expect("build succeeds");

            let agents = std::fs::read_to_string(out.path().join("AGENTS.md"))
                .expect("AGENTS.md was written");
            assert!(
                agents.contains("R:g"),
                "the unscoped rule must survive every audience ({audience:?})"
            );
            assert_eq!(
                agents.contains("R:s"),
                scoped_expected,
                "the rust-scoped rule under audience {audience:?}"
            );
        }
    }

    /// A scope no rule declares is an error — and the reason is sharper than the
    /// unknown-home one. An unknown home emits nothing, which looks wrong; an
    /// unknown scope emits a tree that is *quietly missing every scoped rule*,
    /// which looks like success.
    #[test]
    fn build_with_an_unknown_scope_is_an_error_naming_the_declared_ones() {
        let rules = mixed_rules_dir();
        let out = tempfile::tempdir().expect("out tempdir");

        let err = build(
            rules.path(),
            out.path(),
            &[Target::Agents],
            None,
            &["rsut".to_owned()],
            &[],
            RulesForm::Full,
        )
        .expect_err("an unknown scope must fail");

        match err {
            CliError::UnknownScope { requested, known } => {
                assert_eq!(requested, "rsut");
                assert_eq!(known, vec!["rust".to_owned()]);
            }
            other => panic!("expected UnknownScope, got {other:?}"),
        }
        assert!(
            !out.path().join("AGENTS.md").exists(),
            "nothing may be written before the scope is rejected"
        );
    }

    /// The message must read as an answer in the case that will be commonest
    /// for a long time: a library where nothing is scoped at all.
    #[test]
    fn an_unknown_scope_against_an_unscoped_library_says_so() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );

        let err = build(
            rules.path(),
            out.path(),
            &[Target::Agents],
            None,
            &["rust".to_owned()],
            &[],
            RulesForm::Full,
        )
        .expect_err("an unknown scope must fail");
        assert!(
            err.to_string().contains("no rule in this library declares"),
            "an empty declared-set needs its own message, got: {err}"
        );
    }

    /// `--scope Rust` is rejected at the perimeter as a malformed scope, before
    /// anything is compared — so nothing downstream ever matches raw strings.
    #[test]
    fn a_malformed_scope_is_rejected_before_the_lookup() {
        let rules = mixed_rules_dir();
        let out = tempfile::tempdir().expect("out tempdir");

        let err = build(
            rules.path(),
            out.path(),
            &[Target::Agents],
            None,
            &["Rust".to_owned()],
            &[],
            RulesForm::Full,
        )
        .expect_err("a malformed scope must fail");
        assert!(matches!(err, CliError::Scope(_)), "got {err:?}");
    }

    /// `list --scope` mirrors `list --home`: an audience nothing declares prints
    /// nothing rather than failing, because printing nothing *is* an answer for
    /// a listing. A build or a gate has no such reading, which is why the two
    /// commands treat the same input differently.
    #[test]
    fn list_with_an_undeclared_scope_prints_nothing_and_succeeds() {
        let rules = mixed_rules_dir();
        list(rules.path(), None, &["java".to_owned()], ListFormat::Lines).expect("list succeeds");
        list(rules.path(), None, &["rust".to_owned()], ListFormat::Lines).expect("list succeeds");
        // A malformed scope is still a parse error here — the perimeter binds
        // everywhere, even where an empty result is legitimate.
        assert!(list(rules.path(), None, &["Rust".to_owned()], ListFormat::Lines).is_err());
    }

    #[test]
    fn build_runs_the_whole_pipeline_and_writes_skills() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );
        write_rule(
            rules.path(),
            "r.md",
            &rule_doc("R:r", "{ kind = \"domain\", name = \"rust\" }", "Rust rule"),
        );

        build(
            rules.path(),
            out.path(),
            &[Target::Claude],
            None,
            &[],
            &[],
            RulesForm::Full,
        )
        .expect("build succeeds");

        let skill = std::fs::read_to_string(out.path().join("skills/domain-rust/SKILL.md"))
            .expect("the rust skill was written");
        assert!(skill.contains("[R:r]"));
        assert!(
            skill.contains("<!-- relearn:generated"),
            "carries the guard header"
        );
        assert!(out.path().join("skills/global/SKILL.md").exists());
    }

    /// `--home` narrows the emission to one layer. The case this exists for:
    /// emitting the rules layer into a user scope must carry the domain layer
    /// and *not* the project layer, which is always-resident and would then load
    /// in every session in every repository.
    #[test]
    fn build_with_home_emits_only_that_layer() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "r.md",
            &rule_doc("R:r", "{ kind = \"domain\", name = \"rust\" }", "Rust rule"),
        );
        write_rule(
            rules.path(),
            "p.md",
            &rule_doc(
                "R:p",
                "{ kind = \"project\", path = \"relearn\" }",
                "Project rule",
            ),
        );

        build(
            rules.path(),
            out.path(),
            &[Target::ClaudeRules],
            Some("domain-rust"),
            &[],
            &[RulesLayer::User],
            RulesForm::Full,
        )
        .expect("build succeeds");

        assert!(out.path().join(".claude/rules/domain-rust.md").exists());
        assert!(
            !out.path().join(".claude/rules/project-relearn.md").exists(),
            "the project layer must not follow the domain layer into a user scope"
        );
    }

    /// The install command a user's own notes carried until 2026-10-31 —
    /// `build --out ~ --targets claude-rules --home domain-rust` — would, after
    /// the rules layer became per-destination, write nothing and exit 0. It is
    /// refused instead, naming the flag that fixes it.
    #[test]
    fn a_domain_home_built_into_a_project_layer_is_refused_not_emptied() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "r.md",
            &rule_doc("R:r", "{ kind = \"domain\", name = \"rust\" }", "Rust rule"),
        );
        let layer = RulesLayer::project("someone").expect("non-empty name");
        let err = build(
            rules.path(),
            out.path(),
            &[Target::ClaudeRules],
            Some("domain-rust"),
            &[],
            &[layer],
            RulesForm::Full,
        )
        .expect_err("an empty claude-rules build is refused");
        assert!(
            matches!(err, CliError::HomeNotInRulesLayer { .. }),
            "got {err:?}"
        );
        assert!(!out.path().join(".claude").exists(), "nothing was written");
    }

    /// A home no rule is in is an error, never an empty emission — an empty
    /// emission would make the paired `verify --home` pass over nothing.
    #[test]
    fn build_with_an_unknown_home_is_an_error_naming_the_known_ones() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "r.md",
            &rule_doc("R:r", "{ kind = \"domain\", name = \"rust\" }", "Rust rule"),
        );

        let err = build(
            rules.path(),
            out.path(),
            &[Target::ClaudeRules],
            Some("domain-cobol"),
            &[],
            &[RulesLayer::User],
            RulesForm::Full,
        )
        .expect_err("an unknown home must fail");

        match err {
            CliError::UnknownHome { requested, known } => {
                assert_eq!(requested, "domain-cobol");
                assert_eq!(known, vec!["domain-rust".to_owned()]);
            }
            other => panic!("expected UnknownHome, got {other:?}"),
        }
        assert!(
            !out.path().join(".claude").exists(),
            "nothing is written on the failure path"
        );
    }

    #[test]
    fn build_with_cursor_target_writes_mdc_rules() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "r.md",
            &rule_doc(
                "R:parse-wide",
                "{ kind = \"domain\", name = \"rust\" }",
                "Parse wide",
            ),
        );

        build(
            rules.path(),
            out.path(),
            &[Target::Cursor],
            None,
            &[],
            &[],
            RulesForm::Full,
        )
        .expect("build succeeds");

        let mdc = std::fs::read_to_string(out.path().join(".cursor/rules/parse-wide.mdc"))
            .expect("the cursor rule was written");
        assert!(mdc.contains("globs: **/*.rs"));
        assert!(
            mdc.contains("<!-- relearn:generated"),
            "carries the guard header"
        );
    }

    /// No file system gives an unreadable entry on request, so the listing is
    /// made here. `report`, `aggregate` and `contribute` all read theirs
    /// through this function.
    #[test]
    fn an_entry_a_listing_cannot_give_stops_the_caller() {
        let good = || Ok(PathBuf::from("reports/7f3c9a1e.toml"));
        let bad = || Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        let dir = Path::new("reports");
        assert_eq!(
            listed(dir, [good()].into_iter())
                .expect("a whole listing")
                .len(),
            1
        );
        for entries in [[good(), bad()], [bad(), good()]] {
            match listed(dir, entries.into_iter()) {
                Err(CliError::ContributionWrite { path, .. }) => assert_eq!(path, dir),
                other => panic!("expected an error naming the folder, got {other:?}"),
            }
        }
    }

    #[test]
    fn check_reports_a_parse_failure_by_file() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        write_rule(rules.path(), "broken.md", "not a rule at all");
        assert!(matches!(
            check(rules.path()),
            Err(CliError::Load(LoadError::Parse { .. }))
        ));
    }

    #[test]
    fn check_reports_a_duplicate_tag_as_a_validation_error() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        write_rule(
            rules.path(),
            "a.md",
            &rule_doc("R:dup", "{ kind = \"global\" }", "One"),
        );
        write_rule(
            rules.path(),
            "b.md",
            &rule_doc("R:dup", "{ kind = \"global\" }", "Two"),
        );
        assert!(matches!(
            check(rules.path()),
            Err(CliError::Validate(ValidationError::DuplicateTag(_)))
        ));
    }

    #[test]
    fn build_refuses_to_clobber_and_never_writes_a_partial_tree() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );
        // A human file sitting exactly where the global skill would land.
        let target = out.path().join("skills/global/SKILL.md");
        std::fs::create_dir_all(target.parent().expect("has parent")).expect("mkdir");
        std::fs::write(&target, "human authored\n").expect("seed human file");

        assert!(matches!(
            build(
                rules.path(),
                out.path(),
                &[Target::Claude],
                None,
                &[],
                &[],
                RulesForm::Full
            ),
            Err(CliError::Write(WriteError::WouldClobberUnversioned { .. }))
        ));
        assert_eq!(
            std::fs::read_to_string(&target).expect("read back"),
            "human authored\n",
            "the human file is left untouched"
        );
    }

    #[test]
    fn verify_succeeds_on_a_fresh_build_and_fails_after_drift() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );

        build(
            rules.path(),
            out.path(),
            &[Target::Agents],
            None,
            &[],
            &[],
            RulesForm::Full,
        )
        .expect("build succeeds");
        assert_eq!(
            verify(
                rules.path(),
                out.path(),
                &[Target::Agents],
                None,
                &[],
                &[],
                RulesForm::Full
            )
            .expect("verify runs"),
            ExitCode::SUCCESS,
            "a freshly built tree verifies clean"
        );

        // Hand-edit the generated file; verify must now fail.
        let agents = out.path().join("AGENTS.md");
        let edited = format!(
            "sneaky\n{}",
            std::fs::read_to_string(&agents).expect("read")
        );
        std::fs::write(&agents, edited).expect("tamper");
        assert_eq!(
            verify(
                rules.path(),
                out.path(),
                &[Target::Agents],
                None,
                &[],
                &[],
                RulesForm::Full
            )
            .expect("verify runs"),
            ExitCode::FAILURE,
            "a hand-edited generated file fails verification"
        );
    }

    #[test]
    fn verify_fails_when_a_generated_file_is_missing() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let out = tempfile::tempdir().expect("out tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );
        // Never built: the expected AGENTS.md is absent.
        assert_eq!(
            verify(
                rules.path(),
                out.path(),
                &[Target::Agents],
                None,
                &[],
                &[],
                RulesForm::Full
            )
            .expect("verify runs"),
            ExitCode::FAILURE,
            "a never-built (missing) target fails verification"
        );
    }

    #[test]
    fn list_without_a_filter_lists_all_and_a_missing_dir_is_an_error() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "Global rule"),
        );
        list(rules.path(), None, &[], ListFormat::Lines).expect("list all succeeds");
        list(rules.path(), Some("global"), &[], ListFormat::Lines).expect("filtered list succeeds");

        let missing = rules.path().join("does-not-exist");
        assert!(matches!(
            list(&missing, None, &[], ListFormat::Lines),
            Err(CliError::Load(LoadError::ReadDir { .. }))
        ));
    }

    // ── `list --format tsv` ────────────────────────────────────────────────

    /// Parse one rule document and hand back the rule plus its home slug, which
    /// is what `tsv_row` needs. Going through the real parser rather than
    /// constructing a `Rule` by hand keeps these pins honest: a row is only
    /// meaningful for a rule the library would actually accept.
    fn row_for(doc: &str) -> Result<String, CliError> {
        let dir = tempfile::tempdir().expect("rules tempdir");
        write_rule(dir.path(), "r.md", doc);
        let lib = fsio::load_rules(dir.path())
            .expect("load")
            .validate()
            .expect("validate");
        let rule = lib.rules().first().expect("one rule").clone();
        let slug = HomeSlug::of(rule.home());
        tsv_row(&rule, &slug)
    }

    #[test]
    fn the_header_names_exactly_as_many_columns_as_a_row_has_fields() {
        // The header is the consumer's contract. If it drifts from the row by
        // one column every downstream field is off by one, silently, and the
        // reader gets well-formed nonsense — which is the whole reason this
        // output is checked rather than eyeballed.
        let header = LIST_TSV_COLUMNS.trim_start_matches('#');
        let row = row_for(&rule_doc("R:g", "{ kind = \"global\" }", "T")).expect("a row");
        assert_eq!(
            header.split('\t').count(),
            row.split('\t').count(),
            "header `{header}` and row `{row}` disagree on column count"
        );
    }

    #[test]
    fn an_active_rule_names_no_controls_and_no_recurrence() {
        let row = row_for(&rule_doc("R:g", "{ kind = \"global\" }", "T")).expect("a row");
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[0], "R:g");
        assert_eq!(f[1], "global");
        assert_eq!(f[3], "mined");
        assert_eq!(f[4], "active");
        assert_eq!(f[5], "", "an active rule has no control to name");
        assert_eq!(f[6], "0");
        assert_eq!(
            f[7], "",
            "no recurrence means an empty date, never a fake one"
        );
    }

    #[test]
    fn a_graduated_rule_carries_the_control_that_claims_its_class() {
        // The column that makes the ledger's Layer meaningful: a consumer must
        // be able to tell a rule prose alone holds from one a hook holds.
        let doc = rule_doc("R:g", "{ kind = \"global\" }", "T").replace(
            "status = { kind = \"active\" }",
            "status = { kind = \"graduated\", to = \"hook:no-unwrap-in-src\", date = \"2026-02-02\" }",
        );
        let f: Vec<String> = row_for(&doc)
            .expect("a row")
            .split('\t')
            .map(str::to_owned)
            .collect();
        assert_eq!(f[4], "graduated");
        assert_eq!(f[5], "hook:no-unwrap-in-src");
    }

    #[test]
    fn a_partial_rule_reports_its_controls_without_claiming_the_whole_class() {
        // `Partial` is the variant a naive two-state reading would flatten into
        // `graduated`, which would tell a reviewer the class is covered when the
        // rule itself says part of it is not.
        let doc = rule_doc("R:g", "{ kind = \"global\" }", "T").replace(
            "status = { kind = \"active\" }",
            "status = { kind = \"partial\", by = \"test:t\", uncovered = \"u\", date = \"2026-02-02\" }",
        );
        let f: Vec<String> = row_for(&doc)
            .expect("a row")
            .split('\t')
            .map(str::to_owned)
            .collect();
        assert_eq!(f[4], "partial", "partial must not be reported as graduated");
        assert_eq!(f[5], "test:t");
    }

    #[test]
    fn last_recurrence_is_the_latest_date_not_the_first_written() {
        // Ordered oldest-last in the document on purpose: taking `.first()` or
        // relying on file order would pass on tidy input and be wrong here.
        let doc = rule_doc("R:g", "{ kind = \"global\" }", "T").replace(
            "+++\n\nBody",
            "\n[[recurrence]]\ndate = \"2026-05-05\"\nincident = \"second\"\n\n\
             [[recurrence]]\ndate = \"2026-03-03\"\nincident = \"first\"\n+++\n\nBody",
        );
        let f: Vec<String> = row_for(&doc)
            .expect("a row")
            .split('\t')
            .map(str::to_owned)
            .collect();
        assert_eq!(f[6], "2");
        assert_eq!(f[7], "2026-05-05");
    }

    #[test]
    fn a_control_holding_a_tab_is_refused_rather_than_written() {
        // TSV has no escape. Emitting this would invent a column and the
        // consumer would read every later field shifted, with nothing failing.
        let doc = rule_doc("R:g", "{ kind = \"global\" }", "T").replace(
            "status = { kind = \"active\" }",
            "status = { kind = \"graduated\", to = \"hook:a\tb\", date = \"2026-02-02\" }",
        );
        assert!(
            matches!(row_for(&doc), Err(CliError::TsvField { column, .. }) if column == "controls"),
            "a tab inside a control must be refused, naming the column"
        );
    }

    #[test]
    fn the_tsv_header_is_printed_even_when_no_rule_matches() {
        // An empty table and no output are different facts, and only one of
        // them is a bug in the consumer.
        let rules = tempfile::tempdir().expect("rules tempdir");
        write_rule(
            rules.path(),
            "g.md",
            &rule_doc("R:g", "{ kind = \"global\" }", "T"),
        );
        list(rules.path(), Some("domain-rust"), &[], ListFormat::Tsv)
            .expect("a filter matching nothing still succeeds");
    }

    // ── `new` ───────────────────────────────────────────────────────────────

    // These live in this module rather than in a second test module of their
    // own. `tests/exhaustiveness.rs` truncates a source file at its first test
    // marker and scans what precedes it; a second marker would leave the
    // production code after it unscanned, and the gate refuses to run rather
    // than pass while measuring less than it claims.
    //
    // This comment does not spell the marker out, and that is deliberate: the
    // gate counts occurrences textually, so a comment explaining the rule would
    // itself be the second occurrence and fail it. Which is exactly what
    // happened while writing this.

    /// The minimum viable `new` invocation, with every optional field absent.
    fn minimal<'a>(rules: &'a Path, tag: &'a str) -> NewRule<'a> {
        NewRule {
            rules,
            tag,
            title: "A title",
            error_class: "an error class",
            home: "global",
            on: "2026-09-18",
            origin: "mined",
            source: None,
            approved_by: None,
            approval_control: None,
            approved_on: None,
            incident: Some("what went wrong"),
            incident_file: None,
            body: Some("Do the thing."),
            body_file: None,
            scope: &[],
            dry_run: false,
        }
    }

    /// The load-bearing assertion: what `new` writes is a rule the library
    /// accepts. Not "a file appeared" — `check` is the arbiter for a hand-typed
    /// rule and must be the arbiter for this one, or the command is a second
    /// way to produce a rule that only mostly parses.
    #[test]
    fn what_new_writes_is_a_rule_the_library_validates() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        new_rule(minimal(rules.path(), "R:x")).expect("new succeeds");

        let library = fsio::load_rules(rules.path())
            .expect("the written file loads")
            .validate()
            .expect("and validates");
        assert_eq!(library.rules().len(), 1);
        let rule = &library.rules()[0];
        assert_eq!(rule.tag().as_str(), "R:x");
        assert_eq!(rule.body().as_str(), "Do the thing.");
        assert!(rule.origin().source().is_none());
    }

    /// `--dry-run` writes nothing. A preview that leaves a file behind is worse
    /// than no preview, because the directory now holds a rule nobody decided to
    /// keep.
    #[test]
    fn a_dry_run_writes_nothing() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let mut args = minimal(rules.path(), "R:x");
        args.dry_run = true;
        new_rule(args).expect("dry run succeeds");

        let library = fsio::load_rules(rules.path())
            .expect("the directory loads")
            .validate()
            .expect("an empty library validates");
        assert!(
            library.rules().is_empty(),
            "a dry run must leave the rules directory untouched"
        );
    }

    /// **`new` never replaces an existing rule, even with itself.**
    ///
    /// The regression pin for a real defect, found by running the binary twice
    /// and not by the sibling test below, which had only exercised the
    /// foreign-file case. `fsio::write_rule`'s guard permits overwriting the
    /// *same* rule — correct for `adopt`, which rewrites a rule's authority in
    /// place — so `new` silently replaced a rule with a changed title, throwing
    /// away its incident, its recurrences and its body. A correction lost, by
    /// the tool whose subject is not losing corrections.
    /// `[R:verify-through-production-path]`
    #[test]
    fn new_never_replaces_an_existing_rule_even_with_itself() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        new_rule(minimal(rules.path(), "R:x")).expect("the first create succeeds");

        let mut again = minimal(rules.path(), "R:x");
        again.title = "A different title";
        let err = new_rule(again).expect_err("the second create is refused");
        assert!(
            matches!(err, CliError::RuleExists { .. }),
            "expected a create refusal, got {err:?}"
        );

        let library = fsio::load_rules(rules.path())
            .expect("loads")
            .validate()
            .expect("validates");
        assert_eq!(
            library.rules()[0].title().as_str(),
            "A title",
            "the original rule must survive the refused create"
        );
    }

    /// An occupied target is refused whatever occupies it, and the occupant is
    /// left alone.
    ///
    /// The sibling above covers the occupant being the same rule; this covers a
    /// file that is not a rule at all. Both now raise the same refusal, which is
    /// the honest shape: `new` asks whether the path is free, and that question
    /// is answered before anything has parsed what is there — which is why the
    /// message reports the path and declines to say what is in it.
    #[test]
    fn an_occupied_target_is_refused_and_left_untouched() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        std::fs::write(rules.path().join("x.md"), "not a rule at all\n").expect("seed the target");

        let err = new_rule(minimal(rules.path(), "R:x")).expect_err("the target is occupied");
        assert!(
            matches!(err, CliError::RuleExists { .. }),
            "expected a create refusal, got {err:?}"
        );
        assert_eq!(
            std::fs::read_to_string(rules.path().join("x.md")).expect("still there"),
            "not a rule at all\n",
            "the occupying file must be untouched"
        );
    }

    /// `--home` takes the authorable form, not the slug `list --home` takes.
    #[test]
    fn every_home_kind_is_authorable_and_a_slug_is_not_a_home() {
        for (spec, expected) in [
            ("global", "global"),
            ("domain=low-latency", "domain-low-latency"),
            ("org=acme", "org-acme"),
            ("project=relearn", "project-relearn"),
        ] {
            let home = parse_home_spec(spec).expect("a well-formed home spec");
            assert_eq!(crate::emit::HomeSlug::of(&home).as_str(), expected);
        }
        // The slug is a one-way identity, so feeding one back in is refused
        // rather than guessed at.
        assert!(matches!(
            parse_home_spec("domain-low-latency"),
            Err(CliError::UnknownHomeSpec { .. })
        ));
        assert!(matches!(
            parse_home_spec("domain="),
            Err(CliError::HomeText(_))
        ));
    }

    /// A source reaches the written rule, and only on a codified origin — the
    /// perimeter's rule, reached through this command rather than restated by it.
    #[test]
    fn a_source_is_written_for_a_codified_rule_and_refused_otherwise() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let mut args = minimal(rules.path(), "R:c");
        args.origin = "codified";
        args.source = Some("a page");
        new_rule(args).expect("a codified rule may name its source");
        let library = fsio::load_rules(rules.path())
            .expect("loads")
            .validate()
            .expect("validates");
        assert_eq!(
            library.rules()[0]
                .origin()
                .source()
                .map(SourceArtefact::as_str),
            Some("a page")
        );

        let other = tempfile::tempdir().expect("rules tempdir");
        let mut args = minimal(other.path(), "R:m");
        args.source = Some("a page");
        assert!(matches!(
            new_rule(args),
            Err(CliError::Origin(OriginError::SourceWithoutCodification(_)))
        ));
    }

    /// A mandate needs all three halves of its approval or none.
    #[test]
    fn a_half_given_approval_is_refused() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let mut args = minimal(rules.path(), "R:m");
        args.origin = "mandated";
        args.approved_by = Some("the change board");
        assert!(matches!(new_rule(args), Err(CliError::PartialApproval)));
    }

    /// Prose is required, never defaulted. A placeholder body parses, emits, and
    /// says nothing.
    #[test]
    fn a_missing_body_is_refused_rather_than_defaulted() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let mut args = minimal(rules.path(), "R:x");
        args.body = None;
        assert!(matches!(
            new_rule(args),
            Err(CliError::MissingProse { field: "body" })
        ));
    }

    /// Prose reads from a file, because a paragraph is not a shell argument.
    #[test]
    fn prose_reads_from_a_file() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let body_path = rules.path().join("body.txt");
        std::fs::write(&body_path, "A body from a file.\n").expect("write body");

        let mut args = minimal(rules.path(), "R:x");
        args.body = None;
        args.body_file = Some(&body_path);
        new_rule(args).expect("new succeeds");

        let library = fsio::load_rules(rules.path())
            .expect("loads")
            .validate()
            .expect("validates");
        let rule = library
            .rules()
            .iter()
            .find(|r| r.tag().as_str() == "R:x")
            .expect("the rule was written");
        assert_eq!(rule.body().as_str(), "A body from a file.");
    }

    /// A repeated audience is refused, not silently deduplicated.
    #[test]
    fn a_repeated_scope_is_refused() {
        let rules = tempfile::tempdir().expect("rules tempdir");
        let scopes = vec!["rust".to_owned(), "rust".to_owned()];
        let mut args = minimal(rules.path(), "R:x");
        args.scope = &scopes;
        assert!(matches!(
            new_rule(args),
            Err(CliError::DuplicateScope { .. })
        ));
    }
}
