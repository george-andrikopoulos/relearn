//! The controls pack: `controls-pack/<language>/controls.tsv`, read once into
//! rows that say which control holds which rule, and how much of it.
//!
//! One home for each fact (decision 2026-12-23). The **table** says which
//! control holds which rule, which file a project copies, and whether it covers
//! the whole error class. The **cases** beside it are the proof. `controls.toml`
//! says only what runs the pack (`[pack]`). A **rule's status** names the
//! control. Nothing states a fact another of them owns, so what is left to check
//! is that they agree, and this module and [`super::resolve`] do that.
//!
//! What a row proves is narrow: the control reports its hit case and accepts its
//! clean case, here. Whether the project a reader is working in switched it on
//! is a fact about that project, which `installed` reads and this never claims.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

use super::map::{ControlId, RelPath};
use crate::emit::domain_globs;
use crate::rule::{Home, PackKind, RuleTag, Status, Uncovered};

/// The columns of a `controls.tsv`, in order.
const HEADER: [&str; 6] = [
    "tag",
    "kind",
    "control-id",
    "config-file",
    "covers",
    "uncovered",
];

/// The table's file name in each language's folder.
pub const TABLE: &str = "controls.tsv";

/// The script in each language's folder that runs its cases.
pub const CASE_RUNNER: &str = "run.sh";

/// A folder of the pack, named for the language it holds: `[a-z0-9][a-z0-9-]*`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Language(String);

/// A pack folder's name is not a language name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a language folder `{0}` must match [a-z0-9][a-z0-9-]*")]
pub struct LanguageError(String);

impl Language {
    /// Parse a folder name.
    ///
    /// # Errors
    /// [`LanguageError`] when it is not of that shape.
    pub fn parse(s: impl Into<String>) -> Result<Self, LanguageError> {
        let s = s.into();
        let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        if s.starts_with(ok) && s.chars().all(|c| ok(c) || c == '-') {
            Ok(Language(s))
        } else {
            Err(LanguageError(s))
        }
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a control in this language's folder can reach everything a home
    /// covers. A folder closes the language domain of its own name, and the
    /// library domains in [`LIBRARY_DOMAINS`]. A language domain is one that
    /// [`crate::emit::domain_globs`] gives file patterns to. Every other home,
    /// `shared-state` and `iam` among them, holds in languages no folder speaks
    /// for, whatever the folder is called.
    ///
    /// Wrong in the safe direction for a domain nobody listed: its rule cannot
    /// graduate on the pack until it is.
    #[must_use]
    pub fn closes(&self, home: &Home) -> bool {
        match home {
            Home::Domain { name } => {
                (name.as_str() == self.0 && !domain_globs(name.as_str()).is_empty())
                    || LIBRARY_DOMAINS
                        .iter()
                        .any(|(domain, language)| *domain == name.as_str() && *language == self.0)
            }
            Home::Global | Home::Org { .. } | Home::Project { .. } => false,
        }
    }
}

/// Domains that a folder of another name holds all of: a library or a part of
/// one language, and the browser languages, which one toolchain reads.
const LIBRARY_DOMAINS: &[(&str, &str)] = &[
    ("tokio", "rust"),
    ("rust-std", "rust"),
    ("go-service", "go"),
    ("unsafe-rust", "rust"),
    ("javascript", "web"),
    ("typescript", "web"),
    ("html", "web"),
];

/// How a `WHOLE` row opens a remark about what lies beyond the rule. Without it
/// the cell reads as a part of the class left uncovered, and the row is refused.
const OUTSIDE: &str = "outside the class:";

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// How much of a rule's error class a row says its control holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Covers {
    /// The class cannot happen in code the tool sees.
    Whole,
    /// Some of it, and what a project with the control on can still get wrong.
    Part(Uncovered),
}

/// What a row's evidence lacks on disk: the thing that is not there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gap {
    /// No `cases/<tag>/hit*`.
    HitCase,
    /// No `cases/<tag>/clean*`.
    CleanCase,
    /// The file a project copies is not in the folder.
    ConfigFile(RelPath),
    /// The folder has no `run.sh`, so nothing runs its cases.
    CaseRunner,
}

impl fmt::Display for Gap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Gap::HitCase => f.write_str("no hit case, so nothing shows that it reports"),
            Gap::CleanCase => f.write_str("no clean case, so nothing shows that it can pass"),
            Gap::ConfigFile(path) => write!(f, "the file a project copies, {path}, is not there"),
            Gap::CaseRunner => write!(f, "no {CASE_RUNNER}, so nothing runs its cases"),
        }
    }
}

/// One row: a control, the rule it holds, and the evidence beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackRow {
    tag: RuleTag,
    control: ControlId,
    kind: PackKind,
    config: Vec<RelPath>,
    covers: Covers,
    gaps: Vec<Gap>,
}

impl PackRow {
    /// The rule the control holds.
    #[must_use]
    pub fn tag(&self) -> &RuleTag {
        &self.tag
    }

    /// The control, as a rule's status would name it.
    #[must_use]
    pub fn control(&self) -> &ControlId {
        &self.control
    }

    /// The kind of control.
    #[must_use]
    pub fn kind(&self) -> PackKind {
        self.kind
    }

    /// The files a project copies, relative to the language's folder; at least
    /// one.
    #[must_use]
    pub fn config(&self) -> &[RelPath] {
        &self.config
    }

    /// How much of the class it covers.
    #[must_use]
    pub fn covers(&self) -> &Covers {
        &self.covers
    }

    /// What its evidence lacks; empty when the row is complete.
    #[must_use]
    pub fn gaps(&self) -> &[Gap] {
        &self.gaps
    }
}

/// What is wrong with one line of a table.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RowProblem {
    /// The first line is not the header.
    #[error("the first line must be the header: {}", HEADER.join(" <tab> "))]
    Header,
    /// Not six tab-separated cells.
    #[error("{0} cell(s), and a row has six")]
    Cells(usize),
    /// The tag does not parse.
    #[error("`{0}` is not a rule tag")]
    Tag(String),
    /// A kind outside the vocabulary.
    #[error("kind `{0}` is not one of type | compiler | lint | property | test | detector")]
    Kind(String),
    /// A control id a rule's status could not name.
    #[error(
        "control id `{0}` could not be named by a rule's status: it is empty, holds ` + `, or ends in a `(note)`; write an argument in brackets, as in clippy::disallowed_methods[std::fs::rename]"
    )]
    ControlId(String),
    /// A config file that is missing or not a path inside the folder.
    #[error("config file `{0}` is not a path inside the language's folder")]
    ConfigFile(String),
    /// Neither `WHOLE` nor `PART`.
    #[error("covers `{0}` is not WHOLE or PART")]
    Covers(String),
    /// `PART` with nothing said about the rest.
    #[error("PART must say what is not covered")]
    PartWithoutRest,
    /// `WHOLE` with something said to be uncovered: one of the two is false.
    #[error(
        "WHOLE, and `{0}` is not covered: write PART, or open it with `outside the class:` if the rule does not ask for it"
    )]
    WholeWithRest(String),
    /// One control twice for one rule.
    #[error("{0} is listed twice for one rule")]
    Duplicate(String),
}

/// Every line of one table that could not be read. All of them, because a table
/// is written by hand and a reader who is shown one fault a run fixes one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{language}/{TABLE}: {}", .problems.iter().map(|(line, why)| format!("line {line}: {why}")).collect::<Vec<_>>().join("; "))]
pub struct TableError {
    language: Language,
    problems: Vec<(usize, RowProblem)>,
}

impl TableError {
    /// Each faulty line's number, counted from one, and what is wrong with it.
    #[must_use]
    pub fn problems(&self) -> &[(usize, RowProblem)] {
        &self.problems
    }
}

/// One language's folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguagePack {
    language: Language,
    rows: Vec<PackRow>,
}

impl LanguagePack {
    /// Read a folder: its table, and the `/`-separated paths of every file and
    /// directory in it, relative to the folder.
    ///
    /// # Errors
    /// [`TableError`] when any line does not parse: a row read as absent would
    /// be a control lost.
    pub fn parse(
        language: Language,
        table: &str,
        paths: &BTreeSet<String>,
    ) -> Result<Self, TableError> {
        let mut problems = Vec::new();
        let mut rows = Vec::new();
        let mut seen = HashSet::new();
        let mut lines = table.lines().enumerate().map(|(i, l)| (i + 1, l));
        if lines.next().is_none_or(|(_, l)| !l.split('\t').eq(HEADER)) {
            problems.push((1, RowProblem::Header));
        }
        for (number, line) in lines {
            if line.trim().is_empty() {
                continue;
            }
            match PackRow::parse(line, paths) {
                Ok(row) => {
                    if seen.insert((row.tag.as_str().to_owned(), row.control.to_string())) {
                        rows.push(row);
                    } else {
                        problems.push((number, RowProblem::Duplicate(row.control.to_string())));
                    }
                }
                Err(why) => problems.push((number, why)),
            }
        }
        if problems.is_empty() {
            Ok(LanguagePack { language, rows })
        } else {
            Err(TableError { language, problems })
        }
    }

    /// The language.
    #[must_use]
    pub fn language(&self) -> &Language {
        &self.language
    }

    /// Its rows, in the table's order.
    #[must_use]
    pub fn rows(&self) -> &[PackRow] {
        &self.rows
    }
}

impl PackRow {
    fn parse(line: &str, paths: &BTreeSet<String>) -> Result<Self, RowProblem> {
        let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
        let [tag, kind, id, config, covers, rest] = cells.as_slice() else {
            return Err(RowProblem::Cells(cells.len()));
        };
        // A folder cannot be named `R:x` on every system, so the cases use the
        // bare tag and the column may too.
        let tag = RuleTag::parse(if tag.starts_with("R:") {
            (*tag).to_owned()
        } else {
            format!("R:{tag}")
        })
        .map_err(|_| RowProblem::Tag((*tag).to_owned()))?;
        let kind = PackKind::ALL
            .into_iter()
            .find(|k| k.column() == *kind)
            .ok_or_else(|| RowProblem::Kind((*kind).to_owned()))?;
        let written = format!("{}:{id}", kind.prefix());
        let control = ControlId::parse(&written)
            .ok()
            // The name a status would be read back to, exactly.
            .filter(|c| c.name() == *id)
            .ok_or_else(|| RowProblem::ControlId((*id).to_owned()))?;
        let config = config
            .split([',', ' '])
            .filter(|path| !path.is_empty())
            .map(|path| {
                RelPath::parse(path)
                    .ok()
                    .filter(|p| !p.is_root() && p.as_str() != "-")
                    .ok_or_else(|| RowProblem::ConfigFile(path.to_owned()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if config.is_empty() {
            return Err(RowProblem::ConfigFile(String::new()));
        }
        // `-` is how a table writes an empty cell; it stops here.
        let rest = if *rest == "-" { "" } else { *rest };
        let covers = match *covers {
            "WHOLE" if rest.is_empty() || rest.starts_with(OUTSIDE) => Covers::Whole,
            "WHOLE" => return Err(RowProblem::WholeWithRest(rest.to_owned())),
            "PART" => {
                Covers::Part(Uncovered::parse(rest).map_err(|_| RowProblem::PartWithoutRest)?)
            }
            other => return Err(RowProblem::Covers(other.to_owned())),
        };
        let gaps = gaps(&tag, &config, paths);
        Ok(PackRow {
            tag,
            control,
            kind,
            config,
            covers,
            gaps,
        })
    }
}

fn gaps(tag: &RuleTag, config: &[RelPath], paths: &BTreeSet<String>) -> Vec<Gap> {
    let body = tag.as_str().trim_start_matches("R:");
    let cases = format!("cases/{body}/");
    let has = |stem: &str| {
        paths.iter().any(|p| {
            p.strip_prefix(&cases)
                .and_then(|name| name.strip_prefix(stem))
                // `hit`, `hit.rs`, `hit_test.go`, `hit-2.sql`, and never `hits.rs`.
                .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
        })
    };
    let mut gaps = Vec::new();
    if !has("hit") {
        gaps.push(Gap::HitCase);
    }
    if !has("clean") {
        gaps.push(Gap::CleanCase);
    }
    for file in config {
        if !paths.contains(file.as_str()) {
            gaps.push(Gap::ConfigFile(file.clone())); // allow:clone: the gap owns the path it reports, outliving the row's parse
        }
    }
    if !paths.contains(CASE_RUNNER) {
        gaps.push(Gap::CaseRunner);
    }
    gaps
}

/// The whole pack: every language's folder, in name order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControlsPack {
    languages: Vec<LanguagePack>,
}

impl ControlsPack {
    /// A pack of these folders.
    #[must_use]
    pub fn new(mut languages: Vec<LanguagePack>) -> Self {
        languages.sort_by(|a, b| a.language.cmp(&b.language));
        ControlsPack { languages }
    }

    /// The folders.
    #[must_use]
    pub fn languages(&self) -> &[LanguagePack] {
        &self.languages
    }

    /// Every row that says this control holds this rule. More than one language
    /// may: a rule that holds in several has a control in each.
    #[must_use]
    pub fn rows_for(&self, tag: &RuleTag, control: &ControlId) -> Vec<(&Language, &PackRow)> {
        self.rows()
            .filter(|(_, row)| row.tag == *tag && row.control == *control)
            .collect()
    }

    /// Every row, with its language.
    pub fn rows(&self) -> impl Iterator<Item = (&Language, &PackRow)> {
        self.languages
            .iter()
            .flat_map(|pack| pack.rows.iter().map(move |row| (&pack.language, row)))
    }
}

/// How a rule's status and the pack's table contradict each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disagreement {
    /// `graduated`, and the table says the control covers a part.
    GraduatedOnAPart,
    /// `graduated` on the pack alone, and the rule's home holds in languages
    /// the table's folders say nothing about.
    GraduatedBeyondTheLanguage,
    /// `partial`, and the table says the control covers the whole class of a
    /// home that is that one language.
    PartialOnTheWhole,
}

impl fmt::Display for Disagreement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Disagreement::GraduatedOnAPart => {
                "the rule is graduated and the pack says this control covers a PART of it"
            }
            Disagreement::GraduatedBeyondTheLanguage => {
                "the rule is graduated on the pack alone and its home is wider than the pack's language"
            }
            Disagreement::PartialOnTheWhole => {
                "the rule is partial and the pack says this control covers the WHOLE of it"
            }
        })
    }
}

/// Whether a status and the rows for one of its pack controls say the same
/// thing; the first contradiction, an overclaim before an understatement.
#[must_use]
pub(super) fn disagreement(
    status: &Status,
    home: &Home,
    rows: &[(&Language, &PackRow)],
) -> Option<Disagreement> {
    let all_whole = rows.iter().all(|(_, row)| row.covers == Covers::Whole);
    let closed = rows.iter().any(|(language, _)| language.closes(home));
    match status {
        Status::Graduated { .. } if !all_whole => Some(Disagreement::GraduatedOnAPart),
        Status::Graduated { to, .. } if to.are_all_from_pack() && !closed => {
            Some(Disagreement::GraduatedBeyondTheLanguage)
        }
        Status::Partial { .. } if all_whole && closed => Some(Disagreement::PartialOnTheWhole),
        Status::Graduated { .. }
        | Status::Partial { .. }
        | Status::Active
        | Status::Attic { .. } => None,
    }
}

/// What is wrong with a row, or with the pack, whatever any rule's status says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackFault<'a> {
    /// A row about a rule the corpus does not hold.
    NoSuchRule(&'a Language, &'a PackRow),
    /// A row about a rule whose guidance was withdrawn.
    WithdrawnRule(&'a Language, &'a PackRow),
    /// A row whose evidence is not there.
    Incomplete(&'a Language, &'a PackRow, &'a Gap),
    /// Nothing runs the pack: why, as the resolver's verdict on its runner.
    NotRun(super::Verdict),
}

impl fmt::Display for PackFault<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackFault::NoSuchRule(language, row) => write!(
                f,
                "{language}  {}  {}  no rule in the corpus has this tag",
                row.tag, row.control
            ),
            PackFault::WithdrawnRule(language, row) => write!(
                f,
                "{language}  {}  {}  the rule is in the attic",
                row.tag, row.control
            ),
            PackFault::Incomplete(language, row, gap) => {
                write!(f, "{language}  {}  {}  {gap}", row.tag, row.control)
            }
            PackFault::NotRun(verdict) => write!(f, "nothing runs the pack: {verdict}"),
        }
    }
}
