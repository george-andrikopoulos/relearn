//! `installed` — which controls of the pack a project's own files switch on.
//!
//! The pack proves a control on its cases; a rule's note says it holds "where
//! the controls pack is installed". Whether that is *here* is a fact about one
//! project, and this reads it: the project's configuration files, nothing else.
//! It runs no tool and writes nothing.
//!
//! It says only what it read. For a Rust or Clippy lint it reads the `[lints]`
//! tables, so `ON` and `OFF` are facts. Any other tool's file is searched for
//! the control's name, which shows that the file *mentions* it, on a line that
//! is not a comment: `NAMED`, never `ON`, because `disable: [x]` names x too. A
//! type or a test is a file the project copied: `COPIED`, never `ON`, because a
//! type nobody uses holds nothing.
//!
//! **Must NOT:** perform I/O, or be read by an emitter: no rule's text may
//! depend on what one project installed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::resolve::{ControlsPack, Language, Outcome, PackRow, RelPath};
use crate::rule::PackKind;

/// A project's files: every path, `/`-separated and relative to it, with the
/// text of those [`wanted`] names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    files: BTreeMap<String, Option<String>>,
}

impl Project {
    /// A project with no files.
    #[must_use]
    pub fn new() -> Self {
        Project::default()
    }

    /// Record one file, with its text when it was read.
    pub fn record(&mut self, path: impl Into<String>, text: Option<String>) {
        self.files.insert(path.into(), text);
    }

    /// Every file with one of these names, in path order.
    fn named(&self, names: &[String]) -> Vec<&str> {
        self.files
            .keys()
            .map(String::as_str)
            .filter(|path| names.iter().any(|n| n == file_name(path)))
            .collect()
    }

    fn text(&self, path: &str) -> Option<&str> {
        self.files.get(path).and_then(Option::as_deref)
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// File names one tool reads its configuration from. A project may use any of
/// them, whichever the pack ships.
const SAME_TOOL: &[&[&str]] = &[
    &["clippy.toml", ".clippy.toml"],
    &[
        ".golangci.yml",
        ".golangci.yaml",
        ".golangci.toml",
        ".golangci.json",
    ],
    &["ruff.toml", ".ruff.toml", "pyproject.toml"],
    &["mypy.ini", ".mypy.ini", "setup.cfg", "pyproject.toml"],
    &[
        "eslint.config.js",
        "eslint.config.mjs",
        "eslint.config.cjs",
        "eslint.config.ts",
        "eslint.config.mts",
    ],
    &[".shellcheckrc", "shellcheckrc"],
    &[
        "pom.xml",
        "build.gradle",
        "build.gradle.kts",
        ".mvn/jvm.config",
    ],
];

/// The Cargo manifest, whose `[lints]` tables are read as tables.
const MANIFEST: &str = "Cargo.toml";

/// Where Clippy reads its arguments: the paths of `disallowed-methods` and the
/// like.
const CLIPPY_CONFIG: &[&str] = &["clippy.toml", ".clippy.toml"];

/// Every name a project may give the file a pack ships as `name`. A leading dot
/// does not count, because a pack may ship a dotfile where it can be seen.
fn project_names(name: &str) -> Vec<String> {
    let bare = |n: &str| n.trim_start_matches('.').to_owned();
    let mut names: Vec<String> = SAME_TOOL
        .iter()
        .filter(|group| group.iter().any(|n| bare(n) == bare(name)))
        .flat_map(|group| group.iter().map(|n| (*n).to_owned()))
        .collect();
    if names.is_empty() {
        names.push(name.to_owned());
    }
    names.sort_unstable();
    names.dedup();
    names
}

/// The file names whose text [`findings`] needs. A caller reads these and
/// records every other path without its text.
#[must_use]
pub fn wanted(pack: &ControlsPack) -> BTreeSet<String> {
    pack.rows()
        .flat_map(|(_, row)| row.config())
        .flat_map(|path| project_names(path.file_name()))
        .chain(CLIPPY_CONFIG.iter().map(|n| (*n).to_owned()))
        .chain([MANIFEST.to_owned()])
        .collect()
}

/// What a project's files say about one control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    /// Every package's `[lints]` table sets it to `warn` or higher.
    On,
    /// This manifest sets it to `allow`.
    Off(String),
    /// This file mentions every part of the control's name. What it says about
    /// it was not read.
    Named(String),
    /// The project holds a file of the name the pack ships. Whether anything
    /// uses it was not read.
    Copied(String),
    /// Nothing in the project names this part of it, and neither does the file
    /// the pack ships: the tool reports it by default, if the project runs it.
    ByDefault(String),
    /// Nothing sets it, and why that was concluded.
    Missing(Absence),
}

/// Why a control was read as missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Absence {
    /// The project has none of these files.
    NoFile(Vec<String>),
    /// None of the tool's files names this part of the control.
    NotNamed(String),
    /// This manifest has no `[lints]` entry for this lint.
    NoLintEntry {
        /// The manifest.
        manifest: String,
        /// The lint, as Cargo writes it.
        lint: String,
    },
    /// This manifest does not parse, so it was read as setting nothing.
    Unreadable(String),
}

impl Presence {
    /// The label a line starts with.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Presence::On => "ON",
            Presence::Off(_) => "OFF",
            Presence::Named(_) => "NAMED",
            Presence::Copied(_) => "COPIED",
            Presence::ByDefault(_) => "DEFAULT",
            Presence::Missing(_) => "MISSING",
        }
    }

    /// What this means to a gate. `NAMED`, `COPIED` and `DEFAULT` are not a pass:
    /// whether the control runs was not read.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        match self {
            Presence::On => Outcome::Pass,
            Presence::Named(_) | Presence::Copied(_) | Presence::ByDefault(_) => Outcome::Disarmed,
            Presence::Off(_) | Presence::Missing(_) => Outcome::Fail,
        }
    }
}

impl fmt::Display for Presence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Presence::On => f.write_str("set to warn or higher in every package's [lints]"),
            Presence::Off(path) => write!(f, "set to allow in {path}"),
            Presence::Named(path) => {
                write!(
                    f,
                    "{path} mentions it; whether it is switched on there was not read"
                )
            }
            Presence::Copied(path) => {
                write!(f, "{path} is there; whether anything uses it was not read")
            }
            Presence::ByDefault(part) => write!(
                f,
                "neither the project nor the pack's own file names {part}: on by the tool's default, if the project runs the tool"
            ),
            Presence::Missing(Absence::NoFile(names)) => write!(f, "no {}", names.join(" or ")),
            Presence::Missing(Absence::NotNamed(part)) => {
                write!(f, "no configuration file of its tool mentions {part}")
            }
            Presence::Missing(Absence::NoLintEntry { manifest, lint }) => write!(
                f,
                "{manifest} has no [lints] entry for {lint}; a lint group was not read"
            ),
            Presence::Missing(Absence::Unreadable(manifest)) => {
                write!(f, "{manifest} is not valid TOML")
            }
        }
    }
}

/// One control of the pack, and what the project says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding<'a> {
    language: &'a Language,
    row: &'a PackRow,
    presence: Presence,
}

impl<'a> Finding<'a> {
    /// The pack folder the control is in.
    #[must_use]
    pub fn language(&self) -> &'a Language {
        self.language
    }

    /// The control's row.
    #[must_use]
    pub fn row(&self) -> &'a PackRow {
        self.row
    }

    /// What the project says.
    #[must_use]
    pub fn presence(&self) -> &Presence {
        &self.presence
    }
}

/// Files that show a project is written in a language: exact names, then
/// extensions. A folder that is not here is always reported, because leaving it
/// out would say nothing was missing.
const MARKERS: &[(&str, &[&str], &[&str])] = &[
    ("rust", &["Cargo.toml"], &[]),
    ("go", &["go.mod"], &[]),
    ("java", &[], &[".java"]),
    ("python", &[], &[".py"]),
    ("javascript", &["package.json"], &[]),
    ("typescript", &["tsconfig.json"], &[]),
    ("html", &[], &[".html"]),
    ("shell", &[], &[".sh", ".bash"]),
    ("sql", &[], &[".sql"]),
];

/// The folders of the pack that a project's files say it has a use for.
#[must_use]
pub fn used_by<'a>(pack: &'a ControlsPack, project: &Project) -> Vec<&'a Language> {
    pack.languages()
        .iter()
        .map(crate::resolve::LanguagePack::language)
        .filter(|language| {
            MARKERS
                .iter()
                .find(|(name, _, _)| *name == language.as_str())
                .is_none_or(|(_, names, extensions)| {
                    project.files.keys().any(|path| {
                        names.contains(&file_name(path))
                            || extensions.iter().any(|e| path.ends_with(e))
                    })
                })
        })
        .collect()
}

/// What a project says about every control in these folders, in pack order.
/// `shipped` is the pack's own directory read as a project, which tells a lint
/// the pack has to switch on from one its tool reports by default.
#[must_use]
pub fn findings<'a>(
    pack: &'a ControlsPack,
    shipped: &Project,
    project: &Project,
    languages: &[&Language],
) -> Vec<Finding<'a>> {
    pack.rows()
        .filter(|(language, _)| languages.contains(language))
        .map(|(language, row)| Finding {
            language,
            row,
            presence: presence(row, &Shipped::of(shipped, language, row), project),
        })
        .collect()
}

/// The worst of the findings, or a pass over none.
#[must_use]
pub fn outcome(findings: &[Finding<'_>]) -> Outcome {
    findings
        .iter()
        .map(|f| f.presence.outcome())
        .max()
        .unwrap_or(Outcome::Pass)
}

/// The text of the files a row tells a project to copy.
struct Shipped<'s>(Vec<&'s str>);

impl<'s> Shipped<'s> {
    fn of(pack: &'s Project, language: &Language, row: &PackRow) -> Self {
        Shipped(
            row.config()
                .iter()
                .filter_map(|path| pack.text(&format!("{language}/{path}")))
                .collect(),
        )
    }

    /// Whether a part no file of the project names is one the pack does not
    /// name either. A pack that was not read says nothing, so the part is
    /// missing.
    fn leaves_out(&self, part: &str) -> bool {
        !self.0.is_empty() && !self.0.iter().any(|text| mentions(text, part))
    }
}

fn presence(row: &PackRow, shipped: &Shipped<'_>, project: &Project) -> Presence {
    match row.kind() {
        PackKind::Type | PackKind::Property | PackKind::Test => copied(row.config(), project),
        PackKind::Lint | PackKind::Compiler | PackKind::Detector => {
            let lints = cargo_lints(row);
            if lints.is_empty() {
                mentioned(row, shipped, project)
            } else {
                match lint_levels(&lints, shipped, project) {
                    Presence::On => clippy_arguments(row, project),
                    other => other,
                }
            }
        }
    }
}

fn copied(config: &[RelPath], project: &Project) -> Presence {
    let mut last = None;
    for file in config {
        let names = project_names(file.file_name());
        match project.named(&names).first() {
            Some(path) => last = Some((*path).to_owned()),
            None => return Presence::Missing(Absence::NoFile(names)),
        }
    }
    match last {
        Some(path) => Presence::Copied(path),
        None => Presence::Missing(Absence::NoFile(Vec::new())),
    }
}

/// The parts of a control's name: `clippy::a, clippy::b` is two, and so is
/// `clippy::disallowed_methods[std::fs::rename]`.
fn parts(row: &PackRow) -> Vec<&str> {
    row.control()
        .name()
        .split([',', ' ', '[', ']'])
        .filter(|p| !p.is_empty())
        .collect()
}

const LINT_TOOLS: [&str; 3] = ["clippy", "rustc", "rustdoc"];

/// The parts that are lints Cargo's `[lints]` table can set, as `(tool, lint)`.
/// The compiler's own are written `rustc::<name>`, as Cargo's table is.
fn cargo_lints(row: &PackRow) -> Vec<(&str, String)> {
    parts(row)
        .into_iter()
        .filter_map(|part| part.split_once("::"))
        .filter(|(tool, _)| LINT_TOOLS.contains(tool))
        .map(|(tool, lint)| (tool, lint.replace('-', "_")))
        .collect()
}

/// What `clippy.toml` must also say: a lint such as `disallowed_methods` that is
/// on and has no list reports nothing.
fn clippy_arguments(row: &PackRow, project: &Project) -> Presence {
    let names: Vec<String> = CLIPPY_CONFIG.iter().map(|n| (*n).to_owned()).collect();
    let lint = |part: &str| {
        part.split_once("::")
            .is_some_and(|(tool, _)| LINT_TOOLS.contains(&tool))
    };
    for part in parts(row).into_iter().filter(|p| !lint(p)) {
        if !project
            .named(&names)
            .iter()
            .any(|path| project.text(path).is_some_and(|t| mentions(t, part)))
        {
            return Presence::Missing(Absence::NotNamed(part.to_owned()));
        }
    }
    Presence::On
}

/// Read every package's level for every lint. One package without it is a
/// project without it: the note on a rule makes no exception for a member.
fn lint_levels(lints: &[(&str, String)], shipped: &Shipped<'_>, project: &Project) -> Presence {
    let names = [MANIFEST.to_owned()];
    let mut manifests = Vec::new();
    for path in project.named(&names) {
        let Some(Ok(table)) = project.text(path).map(str::parse::<toml::Table>) else {
            return Presence::Missing(Absence::Unreadable(path.to_owned()));
        };
        manifests.push((path, table));
    }
    let packages: Vec<&(&str, toml::Table)> = manifests
        .iter()
        .filter(|(_, table)| table.contains_key("package"))
        .collect();
    if packages.is_empty() {
        return Presence::Missing(Absence::NoFile(names.to_vec()));
    }
    for (path, table) in packages {
        let own = table.get("lints");
        let inherited = own
            .and_then(|l| l.get("workspace"))
            .and_then(toml::Value::as_bool)
            == Some(true);
        let lints_table = if inherited {
            workspace_of(path, &manifests).and_then(|w| w.get("lints"))
        } else {
            own
        };
        for (tool, lint) in lints {
            let entry = lints_table
                .and_then(|t| t.get(tool))
                .and_then(toml::Value::as_table)
                .and_then(|t| t.iter().find(|(name, _)| name.replace('-', "_") == *lint))
                .map(|(_, value)| value);
            // Written `"deny"` or `{ level = "deny", priority = 1 }`.
            let level = entry.and_then(|e| {
                e.as_str()
                    .or_else(|| e.get("level").and_then(|l| l.as_str()))
            });
            match level {
                Some("warn" | "deny" | "forbid") => {}
                Some("allow") => return Presence::Off((*path).to_owned()),
                None if shipped.leaves_out(lint) => {
                    return Presence::ByDefault(format!("{tool}::{lint}"));
                }
                Some(_) | None => {
                    return Presence::Missing(Absence::NoLintEntry {
                        manifest: (*path).to_owned(),
                        lint: format!("{tool}::{lint}"),
                    });
                }
            }
        }
    }
    Presence::On
}

/// The `[workspace]` table a manifest inherits from: its own, or the nearest
/// above it.
fn workspace_of<'m>(path: &str, manifests: &'m [(&str, toml::Table)]) -> Option<&'m toml::Value> {
    let directory = |p: &str| p.rsplit_once('/').map_or("", |(dir, _)| dir).to_owned();
    let own = directory(path);
    manifests
        .iter()
        .filter(|(candidate, _)| {
            let above = directory(candidate);
            above.is_empty() || own == above || own.starts_with(&format!("{above}/"))
        })
        .filter_map(|(candidate, table)| {
            table
                .get("workspace")
                .map(|w| (directory(candidate).len(), w))
        })
        .max_by_key(|(depth, _)| *depth)
        .map(|(_, workspace)| workspace)
}

/// Whether the files of the control's tools mention every part of its name. A
/// part may be in any of them: one control may be a lint and a pattern.
fn mentioned(row: &PackRow, shipped: &Shipped<'_>, project: &Project) -> Presence {
    let names: Vec<String> = row
        .config()
        .iter()
        .flat_map(|path| project_names(path.file_name()))
        .collect();
    let files = project.named(&names);
    let Some(mut place) = files.first().copied() else {
        return Presence::Missing(Absence::NoFile(names));
    };
    let mut by_default = None;
    for part in parts(row).into_iter().map(without_tool) {
        let holds = |path: &&&str| project.text(path).is_some_and(|t| mentions(t, part));
        match files.iter().find(holds) {
            Some(path) => place = path,
            None if shipped.leaves_out(part) => by_default = Some(part),
            None => return Presence::Missing(Absence::NotNamed(part.to_owned())),
        }
    }
    match by_default {
        Some(part) => Presence::ByDefault(part.to_owned()),
        None => Presence::Named(place.to_owned()),
    }
}

/// `sg:cd-unchecked` is `cd-unchecked` in its tool's file: the prefix says which
/// tool. A `::` path keeps all of itself.
fn without_tool(part: &str) -> &str {
    match part.split_once(':') {
        Some((_, name)) if !name.is_empty() && !name.starts_with(':') => name,
        Some(_) | None => part,
    }
}

/// Whether a line that is not a comment holds the name as a whole word.
fn mentions(text: &str, name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    text.lines()
        .filter(|line| {
            let line = line.trim_start();
            !["#", "//", ";", "*", "/*", "<!--"]
                .iter()
                .any(|mark| line.starts_with(mark))
        })
        .any(|line| {
            line.match_indices(name).any(|(at, _)| {
                !line[..at].ends_with(word) && !line[at + name.len()..].starts_with(word)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolve::LanguagePack;

    fn pack(kind: &str, id: &str, config: &str) -> ControlsPack {
        let table = format!(
            "tag\tkind\tcontrol-id\tconfig-file\tcovers\tuncovered\na\t{kind}\t{id}\t{config}\tWHOLE\t\n"
        );
        let language = Language::parse("rust").expect("a language");
        ControlsPack::new(vec![
            LanguagePack::parse(language, &table, &BTreeSet::new()).expect("a table"),
        ])
    }

    fn read(pack: &ControlsPack, files: &[(&str, &str)]) -> Presence {
        let mut project = Project::new();
        for (path, text) in files {
            project.record(*path, Some((*text).to_owned()));
        }
        let languages = used_by(pack, &project);
        findings(pack, &Project::new(), &project, &languages)
            .first()
            .expect("one row")
            .presence()
            .to_owned()
    }

    const LINT: &str = "[package]\nname='a'\n[lints.clippy]\n";

    #[test]
    fn a_lint_is_on_only_at_warn_or_higher() {
        let pack = pack("lint", "clippy::unwrap_used", "Cargo.lints.toml");
        let at = |level: &str| {
            read(
                &pack,
                &[("Cargo.toml", &format!("{LINT}unwrap_used = {level}\n"))],
            )
        };
        assert_eq!(at("\"warn\""), Presence::On);
        assert_eq!(at("{ level = \"deny\", priority = 1 }"), Presence::On);
        assert_eq!(at("\"allow\""), Presence::Off("Cargo.toml".to_owned()));
        assert_eq!(read(&pack, &[("Cargo.toml", LINT)]).label(), "MISSING");
        // A comment is not a setting, and a group is not this lint.
        let commented = format!("{LINT}# unwrap_used = \"deny\"\nrestriction = \"deny\"\n");
        assert_eq!(
            read(&pack, &[("Cargo.toml", &commented)]).label(),
            "MISSING"
        );
    }

    #[test]
    fn a_member_that_does_not_inherit_the_workspace_table_is_missing_it() {
        // Cargo ignores `[workspace.lints]` for a member that does not say
        // `lints.workspace = true`, and says nothing about it.
        let pack = pack("lint", "clippy::unwrap_used", "Cargo.lints.toml");
        let workspace =
            "[workspace]\nmembers=['a','b']\n[workspace.lints.clippy]\nunwrap_used='deny'\n";
        let inherits = "[package]\nname='a'\n[lints]\nworkspace=true\n";
        let does_not = "[package]\nname='b'\n";
        assert_eq!(
            read(
                &pack,
                &[("Cargo.toml", workspace), ("a/Cargo.toml", inherits)]
            ),
            Presence::On
        );
        assert_eq!(
            read(
                &pack,
                &[
                    ("Cargo.toml", workspace),
                    ("a/Cargo.toml", inherits),
                    ("b/Cargo.toml", does_not)
                ]
            ),
            Presence::Missing(Absence::NoLintEntry {
                manifest: "b/Cargo.toml".to_owned(),
                lint: "clippy::unwrap_used".to_owned()
            })
        );
    }

    #[test]
    fn a_lint_with_an_argument_needs_the_argument_too() {
        let pack = pack(
            "lint",
            "clippy::disallowed_methods[std::fs::rename]",
            "Cargo.lints.toml, clippy.toml",
        );
        let manifest = format!("{LINT}disallowed_methods = \"deny\"\n");
        assert_eq!(
            read(&pack, &[("Cargo.toml", &manifest)]),
            Presence::Missing(Absence::NotNamed("std::fs::rename".to_owned()))
        );
        let config = "disallowed-methods = [{ path = \"std::fs::rename\" }]\n";
        assert_eq!(
            read(&pack, &[("Cargo.toml", &manifest), ("clippy.toml", config)]),
            Presence::On
        );
    }

    #[test]
    fn a_name_in_another_tools_file_is_named_and_never_on() {
        let pack = pack("lint", "errcheck", "golangci.yml");
        let config = "linters:\n  disable:\n    - errcheck\n";
        let named = read(
            &pack,
            &[
                ("go.mod", ""),
                ("Cargo.toml", ""),
                (".golangci.yaml", config),
            ],
        );
        assert_eq!(named, Presence::Named(".golangci.yaml".to_owned()));
        assert_eq!(named.outcome(), Outcome::Disarmed);
        for text in ["# errcheck\n", "  - errcheck-extra\n"] {
            assert_eq!(
                read(&pack, &[("Cargo.toml", ""), (".golangci.yml", text)]).label(),
                "MISSING",
                "{text}"
            );
        }
    }

    #[test]
    fn a_control_the_pack_does_not_name_either_is_on_by_default_and_not_missing() {
        // ShellCheck reports SC2164 with an empty rc file. Calling it missing
        // would send a reader to add a line the pack does not have.
        let pack = pack("lint", "SC2164 sg:cd-unchecked", "shellcheckrc rules.yml");
        let mut shipped = Project::new();
        shipped.record("rust/shellcheckrc", Some("enable=all\n".to_owned()));
        shipped.record("rust/rules.yml", Some("id: cd-unchecked\n".to_owned()));
        let read = |rules: &str| {
            let mut project = Project::new();
            project.record("Cargo.toml", None);
            project.record(".shellcheckrc", Some(String::new()));
            project.record("rules.yml", Some(rules.to_owned()));
            let languages = used_by(&pack, &project);
            findings(&pack, &shipped, &project, &languages)[0]
                .presence()
                .to_owned()
        };
        assert_eq!(
            read("id: cd-unchecked\n"),
            Presence::ByDefault("SC2164".to_owned())
        );
        assert_eq!(
            read("id: other\n"),
            Presence::Missing(Absence::NotNamed("cd-unchecked".to_owned()))
        );
    }

    #[test]
    fn a_type_is_copied_or_missing_and_never_on() {
        let pack = pack("type", "Permit", "src/permit.rs");
        let found = read(&pack, &[("Cargo.toml", ""), ("crates/a/src/permit.rs", "")]);
        assert_eq!(found, Presence::Copied("crates/a/src/permit.rs".to_owned()));
        assert_eq!(found.outcome(), Outcome::Disarmed);
        assert_eq!(read(&pack, &[("Cargo.toml", "")]).label(), "MISSING");
    }

    #[test]
    fn a_folder_is_left_out_only_when_its_language_is_known_to_be_absent() {
        let table = "tag\tkind\tcontrol-id\tconfig-file\tcovers\tuncovered\n";
        let folder = |name: &str| {
            let language = Language::parse(name).expect("a language");
            LanguagePack::parse(language, table, &BTreeSet::new()).expect("a table")
        };
        let pack = ControlsPack::new(vec![folder("go"), folder("rust"), folder("cobol")]);
        let mut project = Project::new();
        project.record("x/Cargo.toml", None);
        let used: Vec<&str> = used_by(&pack, &project)
            .iter()
            .map(|l| l.as_str())
            .collect();
        assert_eq!(used, ["cobol", "rust"]);
    }
}
