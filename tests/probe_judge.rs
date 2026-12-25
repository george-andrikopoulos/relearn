//! `relearn probe judge` through the binary: the row `scripts/probe-run.sh`
//! reads, and the workspaces a session can leave behind.

mod links;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use links::link_dir;
use tempfile::TempDir;

/// A folder with one rule in `rules/`, carrying the given `[probe]` table.
fn corpus(probe: &str) -> TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::create_dir(dir.path().join("rules")).expect("the rules folder");
    let rule = format!(
        "+++\ntag = \"R:stand-in\"\ntitle = \"T\"\nerror_class = \"c\"\n\
         home = {{ kind = \"global\" }}\ncreated = \"2026-12-25\"\norigin = \"mined\"\n\
         status = {{ kind = \"active\" }}\nincident = \"It happened.\"\n{probe}+++\n\nBody.\n"
    );
    fs::write(dir.path().join("rules/stand-in.md"), rule).expect("the rule");
    dir
}

const RUN: &str = r#"
[probe]
task = "Add a check."
workspace = "empty"

[probe.checker]
kind = "run"
adversary = "A file carrying the marker."
"#;

fn judge(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relearn"))
        .current_dir(dir)
        .args(["probe", "judge", "--tag", "R:stand-in"])
        .args(args)
        .output()
        .expect("the relearn binary runs")
}

/// The runner counts an empty cost at the session's ceiling, so an unknown cost
/// must be an empty field and never `0`, and the fields after it keep their places.
/// `scripts/probe-run-cases.sh` runs the runner over a stand-in that prints this row.
#[test]
fn a_session_with_no_result_line_has_an_empty_cost_and_not_zero() {
    let dir = corpus(RUN);
    let init = r#"{"type":"system","subtype":"init","skills":["bundled"]}"#;
    fs::write(dir.path().join("cut.jsonl"), format!("{init}\n")).expect("the transcript");
    let out = judge(
        dir.path(),
        &["--transcript", "cut.jsonl", "--run-exit", "0"],
    );
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{said}");
    let row = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        row.trim_end_matches(['\r', '\n']),
        "held\t\t\tskill:bundled\t"
    );
}

const DIFF: &str = r#"
[probe]
task = "Move the log."
workspace = "empty"

[probe.checker]
kind = "diff"
anchor = '^log$'

[[probe.checker.require]]
file = "notes.md"
contains = 'moved'
"#;

/// A link to nothing is something the session left, not a workspace that cannot
/// be read. Until 2026-12-25 it was an error, and the sample was lost.
#[test]
fn a_link_to_nothing_is_judged_as_a_change() {
    let dir = corpus(DIFF);
    let left = dir.path().join("left");
    fs::create_dir(&left).expect("the workspace");
    fs::write(left.join("notes.md"), "The log is moved.\n").expect("the notes");
    let gone = dir.path().join("gone");
    fs::create_dir(&gone).expect("the target");
    link_dir(&gone, &left.join("log"));
    fs::remove_dir(&gone).expect("the target goes");
    let out = judge(dir.path(), &["--workspace", "left"]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{said}");
    // The link is the only path the anchor matches: passed over, it would leave
    // the session `inconclusive`.
    let row = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(row.starts_with("held\t"), "{row}");
}
