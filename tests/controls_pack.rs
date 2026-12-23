//! The controls pack: a rule's status may name a control a project copies, and
//! what that says is checked from three sides.
//!
//! - **The pack against the corpus**, through the real binary: a row names a
//!   rule that exists, its cases and files are there, a gate runs them, and
//!   `WHOLE` and `PART` agree with `graduated` and `partial`.
//! - **The rule's text**: no status that names a pack control costs a rule its
//!   text in any layer, because the layer cannot know the pack is installed
//!   (`tests/properties.rs::a_pack_control_never_costs_a_rule_its_text`).
//! - **A project against the pack**: `relearn installed` reads what one project
//!   switches on, and writes nothing.
//!
//! The controls themselves run in `scripts/controls-pack.sh`, not here: they
//! need each language's own tools.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use proptest::prelude::*;
use relearn::fsio;
use relearn::library::Library;
use relearn::resolve::{self, ControlMap, ControlsPack, Found, Language, LanguagePack, Snapshot};
use relearn::rule::{Home, Rule, parse_document};

const HEADER: &str = "tag\tkind\tcontrol-id\tconfig-file\tcovers\tuncovered\n";

const MAP: &str = r#"here = "corpus"

[pack]
path = "controls-pack"
runner = "scripts/controls-pack.sh"
invoked_by = [".githooks/pre-push", "scripts/check.sh"]
"#;

/// A rule homed in `home` with `status`, both as a rule file writes them.
fn rule(home: &str, status: &str) -> String {
    format!(
        r#"+++
tag = "R:a"
title = "A synthetic rule"
error_class = "a synthetic error class"
home = {home}
created = "2026-12-23"
origin = "mined"
status = {status}
incident = "Synthetic."
+++

Synthetic.
"#
    )
}

const RUST: &str = r#"{ kind = "domain", name = "rust" }"#;
const PARTIAL: &str =
    r#"{ kind = "partial", by = "lint:clippy::x", uncovered = "the rest", date = "2026-12-23" }"#;
const GRADUATED: &str = r#"{ kind = "graduated", to = "lint:clippy::x", date = "2026-12-23" }"#;
const PART: &str = "R:a\tlint\tclippy::x\tlints.toml\tPART\tthe rest\n";
const WHOLE: &str = "R:a\tlint\tclippy::x\tlints.toml\tWHOLE\t\n";

/// A repository holding one rule and a pack of one Rust folder with this row.
fn repository(status: &str, row: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    let write = |path: &str, text: &str| {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("create the directory");
        fs::write(path, text).expect("write a file");
    };
    write("rules/a.md", &rule(RUST, status));
    write("controls.toml", MAP);
    write(".githooks/pre-push", "bash scripts/check.sh\n");
    write("scripts/check.sh", "bash scripts/controls-pack.sh\n");
    write("scripts/controls-pack.sh", "bash \"$folder/run.sh\"\n");
    write("controls-pack/README.md", "not a language\n");
    write("controls-pack/rust/run.sh", "echo a\n");
    write("controls-pack/rust/lints.toml", "");
    write("controls-pack/rust/cases/a/hit.rs", "");
    write("controls-pack/rust/cases/a/clean.rs", "");
    write("controls-pack/rust/controls.tsv", &format!("{HEADER}{row}"));
    dir
}

fn relearn(args: &[&str], dir: &Path) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_relearn"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run the relearn binary");
    let code = output.status.code().expect("an exit code, not a signal");
    (
        code,
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

#[test]
fn a_row_with_its_cases_and_a_gate_resolves_and_says_only_what_it_proves() {
    for (status, row) in [(PARTIAL, PART), (GRADUATED, WHOLE)] {
        let dir = repository(status, row);
        let (code, out) = relearn(&["controls"], dir.path());
        assert_eq!(code, 0, "{out}");
        assert!(out.starts_with("RESOLVED_AND_WIRED"), "{out}");
        assert!(out.contains("proved on its cases"), "{out}");
        assert!(
            out.contains("whether a project installed it is not checked here"),
            "{out}"
        );
    }
}

#[test]
fn a_status_that_claims_more_or_less_than_the_row_fails() {
    for (status, row, says) in [
        (GRADUATED, PART, "covers a PART"),
        (PARTIAL, WHOLE, "covers the WHOLE"),
    ] {
        let dir = repository(status, row);
        let (code, out) = relearn(&["controls"], dir.path());
        assert_eq!(code, 1, "{out}");
        assert!(out.starts_with("COVERAGE_DISAGREES"), "{out}");
        assert!(out.contains(says), "{out}");
    }
}

#[test]
fn a_row_without_its_evidence_is_not_wired() {
    for (remove, says) in [
        ("controls-pack/rust/cases/a/hit.rs", "no hit case"),
        ("controls-pack/rust/cases/a/clean.rs", "no clean case"),
        ("controls-pack/rust/lints.toml", "lints.toml, is not there"),
        ("controls-pack/rust/run.sh", "no run.sh"),
    ] {
        let dir = repository(PARTIAL, PART);
        fs::remove_file(dir.path().join(remove)).expect("remove one file");
        let (code, out) = relearn(&["controls"], dir.path());
        assert_eq!(code, 1, "{remove}: {out}");
        assert!(out.starts_with("RESOLVED_NOT_WIRED"), "{remove}: {out}");
        assert!(out.contains(says), "{remove}: {out}");
        // Said of the row itself too, whether or not a status names it.
        assert!(out.contains("PACK_FAULT"), "{remove}: {out}");
    }
}

#[test]
fn a_pack_that_no_gate_runs_is_not_wired_at_whichever_link_is_missing() {
    for silent in [
        ".githooks/pre-push",
        "scripts/check.sh",
        "scripts/controls-pack.sh",
    ] {
        let dir = repository(PARTIAL, PART);
        fs::write(dir.path().join(silent), "true\n").expect("silence one link");
        let (code, out) = relearn(&["controls"], dir.path());
        assert_eq!(code, 1, "{silent}: {out}");
        assert!(out.starts_with("RESOLVED_NOT_WIRED"), "{silent}: {out}");
        assert!(out.contains("nothing runs the pack"), "{silent}: {out}");
    }
}

#[test]
fn a_control_the_pack_has_no_row_for_is_unmapped() {
    let dir = repository(PARTIAL, "");
    let (code, out) = relearn(&["controls"], dir.path());
    assert_eq!(code, 1, "{out}");
    assert!(out.starts_with("UNMAPPED"), "{out}");
}

#[test]
fn a_row_for_a_rule_that_does_not_exist_fails_and_one_nobody_names_is_an_offer() {
    let offered = "R:a\tlint\tclippy::y\tlints.toml\tPART\tthe rest\n";
    let dir = repository(PARTIAL, &format!("{PART}{offered}"));
    let (code, out) = relearn(&["controls"], dir.path());
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("1 pack control(s) no status names"), "{out}");

    let stray = PART.replace("R:a", "R:renamed");
    let dir = repository(PARTIAL, &format!("{PART}{stray}"));
    let (code, out) = relearn(&["controls"], dir.path());
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("no rule in the corpus has this tag"), "{out}");
}

#[test]
fn a_pack_control_has_one_home_and_the_map_is_not_it() {
    let dir = repository(PARTIAL, PART);
    let entry =
        "\n[[control]]\ncontrol = \"lint:clippy::x\"\nroot = \"corpus\"\npath = \"clippy.toml\"\n";
    fs::write(dir.path().join("controls.toml"), format!("{MAP}{entry}")).expect("write the map");
    let (code, out) = relearn(&["controls"], dir.path());
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("controls.tsv"), "{out}");
}

#[test]
fn every_faulty_line_of_a_table_is_reported_at_once() {
    let rows = [
        "R:a\tlint\tclippy::x\tlints.toml\tPART\t-\n",
        "R:a\tlint\tclippy::x\tlints.toml\tWHOLE\tone more thing\n",
        "R:a\tlint\tclippy::x (in src)\tlints.toml\tWHOLE\t\n",
        "R:a\thook\tx\tlints.toml\tWHOLE\t\n",
        "R:a\tlint\tclippy::x\t../lints.toml\tWHOLE\t\n",
        "R:a\tlint\tclippy::x\tlints.toml\tMOST\t\n",
        "not a tag\tlint\tclippy::x\tlints.toml\tWHOLE\t\n",
        "R:a\tlint\n",
    ];
    let dir = repository(PARTIAL, &rows.concat());
    let (code, out) = relearn(&["controls"], dir.path());
    assert_eq!(code, 2, "{out}");
    for line in 2..=rows.len() + 1 {
        assert!(
            out.contains(&format!("line {line}: ")),
            "line {line}: {out}"
        );
    }
}

// ---------------------------------------------------------------------------
// The law behind the examples.
// ---------------------------------------------------------------------------

/// The homes a pack folder called `rust` closes, and some it does not.
const HOMES: [(&str, bool); 5] = [
    (RUST, true),
    (r#"{ kind = "domain", name = "tokio" }"#, true),
    (r#"{ kind = "domain", name = "go" }"#, false),
    (r#"{ kind = "domain", name = "shared-state" }"#, false),
    (r#"{ kind = "global" }"#, false),
];

fn synthetic(home: &str, status: &str) -> Option<Rule> {
    parse_document(&rule(home, status)).ok()
}

proptest! {
    /// A control from the pack is wired exactly when its evidence is all there,
    /// a gate runs it, and the status claims what the row says. In particular no
    /// graduated rule is wired on a PART row, or in a home wider than Rust.
    #[test]
    fn a_pack_control_is_wired_only_when_nothing_is_claimed_beyond_its_row(
        home in 0usize..HOMES.len(),
        graduated in any::<bool>(),
        whole in any::<bool>(),
        present in proptest::collection::vec(any::<bool>(), 4),
        run in any::<bool>(),
    ) {
        let (home, closed) = HOMES[home];
        let status = if graduated { GRADUATED } else { PARTIAL };
        let Some(rule) = synthetic(home, status) else {
            // Refused by the parser: a graduation wider than any language.
            prop_assert!(graduated && home.contains("global"));
            return Ok(());
        };
        let library = Library::from_rules(vec![rule]).validate().expect("one rule validates");
        let paths: BTreeSet<String> = ["cases/a/hit.rs", "cases/a/clean.rs", "lints.toml", "run.sh"]
            .iter()
            .zip(&present)
            .filter(|(_, there)| **there)
            .map(|(path, _)| (*path).to_owned())
            .collect();
        let table = format!("{HEADER}{}", if whole { WHOLE } else { PART });
        let folder = LanguagePack::parse(
            Language::parse("rust").expect("a language"),
            &table,
            &paths,
        )
        .expect("the table parses");

        let map = ControlMap::parse(MAP).expect("the map parses");
        let mut snapshot = Snapshot::new();
        snapshot.supply(map.here().clone());
        let texts = ["bash run.sh", "bash check.sh", if run { "bash controls-pack.sh" } else { "" }];
        let place = map.pack().expect("the map has a pack");
        let files = std::iter::once(place.runner()).chain(place.invoked_by().links());
        for (path, text) in files.zip(texts) {
            snapshot.record(map.here(), path.clone(), Found::File(text.to_owned()));
        }
        snapshot.supply_pack(ControlsPack::new(vec![folder]));

        let resolution = resolve::resolve(&library, &map, &snapshot, None);
        let wired = resolution.rows()[0].verdict().label() == "RESOLVED_AND_WIRED";
        let agrees = if graduated { whole && closed } else { !(whole && closed) };
        prop_assert_eq!(wired, agrees && run && present.iter().all(|p| *p));
        prop_assert_eq!(wired, resolution.outcome() == resolve::Outcome::Pass);
    }
}

#[test]
fn a_folder_named_for_a_cross_language_home_does_not_close_it() {
    // A folder may be called `shared-state` and hold Rust and Go cases. What it
    // proves is about Rust and Go, and the home is about every language.
    let folder = Language::parse("shared-state").expect("a name");
    let home = Home::domain("shared-state").expect("a home");
    assert!(!folder.closes(&home));
}

// ---------------------------------------------------------------------------
// `relearn installed`, on the pack this repository ships.
// ---------------------------------------------------------------------------

fn shipped_pack() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("controls-pack")
}

/// A one-package Rust project whose `[lints.clippy]` table holds `lints`.
fn project(lints: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::write(
        dir.path().join("Cargo.toml"),
        format!("[package]\nname = \"p\"\nversion = \"0.0.0\"\n\n[lints.clippy]\n{lints}"),
    )
    .expect("write a manifest");
    dir
}

#[test]
fn installed_reports_what_a_project_switches_on_and_writes_nothing() {
    let pack = tempfile::tempdir().expect("a temp dir");
    let folder = pack.path().join("rust");
    fs::create_dir_all(&folder).expect("create the folder");
    fs::write(
        folder.join("controls.tsv"),
        format!("{HEADER}{PART}{}", PART.replace("clippy::x", "clippy::y")),
    )
    .expect("write the table");
    let run = |lints: &str| {
        let dir = project(lints);
        let args = ["installed", "--pack", &pack.path().display().to_string()];
        let (code, out) = relearn(&args, dir.path());
        let left: Vec<_> = fs::read_dir(dir.path()).expect("read back").collect();
        assert_eq!(left.len(), 1, "the project gained a file");
        (code, out)
    };
    let (code, out) = run("x = \"deny\"\ny = \"warn\"\n");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("2 on"), "{out}");

    let (code, out) = run("x = \"deny\"\n");
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("ON        rust  R:a  lint:clippy::x"), "{out}");
    assert!(out.contains("MISSING   rust  R:a  lint:clippy::y"), "{out}");

    let (code, out) = run("x = \"deny\"\ny = \"allow\"\n");
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("OFF       rust  R:a  lint:clippy::y"), "{out}");
}

#[test]
fn installed_compares_nothing_with_a_project_no_folder_applies_to_and_does_not_pass() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pack = tempfile::tempdir().expect("a temp dir");
    let folder = pack.path().join("rust");
    fs::create_dir_all(&folder).expect("create the folder");
    fs::write(folder.join("controls.tsv"), format!("{HEADER}{PART}")).expect("write the table");
    let pack = pack.path().display().to_string();
    let (code, out) = relearn(&["installed", "--pack", &pack], dir.path());
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("NOT READ: rust"), "{out}");

    // Asked for by name it is compared, and a name the pack lacks is refused.
    let named = |language: &str| {
        relearn(
            &["installed", "--pack", &pack, "--language", language],
            dir.path(),
        )
    };
    assert_eq!(named("rust").0, 1);
    let (code, out) = named("cobol");
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("no such folder"), "{out}");
}

/// Every file the shipped pack tells a project to copy is one `installed` can
/// look for: it reads the folder, and a project with nothing is missing it all.
#[test]
fn the_shipped_pack_reads_and_an_empty_project_has_none_of_it() {
    let pack = fsio::read_controls_pack(&shipped_pack()).expect("the shipped pack reads");
    let all: Vec<&Language> = pack
        .languages()
        .iter()
        .map(LanguagePack::language)
        .collect();
    let project = relearn::installed::Project::new();
    let findings = relearn::installed::findings(&pack, &project, &project, &all);
    assert_eq!(findings.len(), pack.rows().count());
    assert!(!findings.is_empty(), "the shipped pack holds no control");
    for finding in findings {
        assert_eq!(
            finding.presence().label(),
            "MISSING",
            "{}",
            finding.row().control()
        );
    }
}
