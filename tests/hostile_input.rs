//! What the real binary does with input nobody meant to give it.
//!
//! Each case was reproduced against the build before its fix (2026-12-23). They
//! run the binary rather than the library, because most of them were a right
//! error with the wrong exit code, or no error at all
//! (`[R:verdict-survives-the-channel]`).

mod links;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use links::link_dir;
use tempfile::TempDir;

const BODY: &str =
    "* **Do the thing.** It is short.\n\nFailure-mode check: **was the thing done?**\n";

fn rule(tag: &str, home: &str, status: &str) -> String {
    format!(
        "+++\ntag = \"R:{tag}\"\ntitle = \"Title of {tag}\"\nerror_class = \"a mistake\"\n\
         home = {home}\ncreated = \"2026-08-16\"\norigin = \"mined\"\nstatus = {status}\n\
         incident = \"It happened.\"\n+++\n\n{BODY}"
    )
}

fn plain(tag: &str) -> String {
    rule(tag, "{ kind = \"global\" }", "{ kind = \"active\" }")
}

/// A folder with `rules/` in it, holding `files`.
fn corpus(files: &[(&str, String)]) -> TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::create_dir(dir.path().join("rules")).expect("the rules dir");
    for (name, text) in files {
        fs::write(dir.path().join("rules").join(name), text).expect("a rule file");
    }
    dir
}

/// Run the binary in `dir`.
fn relearn(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relearn"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("the relearn binary runs")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Every file under `dir`, relative and `/`-separated.
fn tree(dir: &Path) -> Vec<String> {
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    let mut found = Vec::new();
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).expect("a readable folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let below = path.strip_prefix(dir).expect("under dir");
                found.push(below.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_rule_file_with_an_upper_case_extension_is_read() {
    let dir = corpus(&[("a.md", plain("a")), ("b.MD", plain("b"))]);
    let out = relearn(dir.path(), &["list"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.contains("R:a") && text.contains("R:b"), "{text}");
}

#[test]
fn a_field_the_kind_has_no_meaning_for_stops_the_build() {
    let global = "{ kind = \"global\" }";
    let active = "{ kind = \"active\" }";
    for (home, status, field) in [
        ("{ kind = \"global\", path = \"x\" }", active, "path"),
        (
            "{ kind = \"domain\", name = \"rust\", path = \"x\" }",
            active,
            "path",
        ),
        (
            "{ kind = \"project\", path = \"x\", name = \"y\" }",
            active,
            "name",
        ),
        ("{ kind = \"global\", naem = \"x\" }", active, "naem"),
        (
            global,
            "{ kind = \"active\", uncovered = \"half of it\" }",
            "uncovered",
        ),
        (global, "{ kind = \"active\", to = \"hook:x\" }", "to"),
        (
            global,
            "{ kind = \"graduated\", to = \"hook:x\", date = \"2026-12-01\", uncovered = \"half\" }",
            "uncovered",
        ),
        (global, "{ kind = \"active\", because = \"x\" }", "because"),
    ] {
        let dir = corpus(&[("a.md", rule("a", home, status))]);
        let out = relearn(dir.path(), &["check"]);
        assert_eq!(out.status.code(), Some(1), "{home} {status}");
        let said = stderr(&out);
        assert!(said.contains(field), "{home} {status}: {said}");
    }
}

#[test]
fn a_tag_held_by_a_file_of_another_name_is_not_written_twice() {
    let dir = corpus(&[("old-name.md", plain("held"))]);
    let prose = ["--incident", "It happened.", "--body", BODY];
    let mut args = vec![
        "new",
        "--tag",
        "R:held",
        "--title",
        "T",
        "--error-class",
        "c",
        "--home",
        "global",
        "--on",
        "2026-12-23",
    ];
    args.extend(prose);
    let out = relearn(dir.path(), &args);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("old-name.md"), "{}", stderr(&out));
    assert_eq!(tree(&dir.path().join("rules")), ["old-name.md"]);
}

#[test]
fn a_file_that_only_quotes_the_marker_is_not_overwritten() {
    let dir = corpus(&[("a.md", plain("a"))]);
    let mine = "# My notes\n\nEvery output carries `<!-- relearn:generated` at its end.\n";
    fs::write(dir.path().join("AGENTS.md"), mine).expect("the notes");
    let out = relearn(dir.path(), &["build", "--targets", "agents"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let after = fs::read_to_string(dir.path().join("AGENTS.md")).expect("the notes");
    assert_eq!(after, mine);
}

#[test]
fn a_file_where_a_folder_must_go_stops_the_build_before_it_writes() {
    let dir = corpus(&[("a.md", plain("a"))]);
    let out_dir = dir.path().join("out");
    fs::create_dir(&out_dir).expect("out");
    fs::write(out_dir.join(".cursor"), "a file\n").expect("the file in the way");
    let out = relearn(
        dir.path(),
        &["build", "--targets", "claude,cursor", "--out", "out"],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(tree(&out_dir), [".cursor"]);
}

#[test]
fn verify_names_every_generated_file_whose_rule_is_gone() {
    let gate = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("rules/borrow-in-signatures.md"),
    )
    .expect("a rule with a gate");
    let dir = corpus(&[("borrow-in-signatures.md", gate), ("a.md", plain("a"))]);
    for targets in ["repo", "cursor"] {
        let args = ["--targets", targets, "--out", "out"];
        let built = relearn(dir.path(), &[&["build"], &args[..]].concat());
        assert!(built.status.success(), "{}", stderr(&built));
    }
    let scripts: Vec<String> = tree(&dir.path().join("out"))
        .into_iter()
        .filter(|p| p.starts_with("gates/") && p.contains("pass-by-value"))
        .collect();
    assert_eq!(scripts.len(), 1, "{scripts:?}");
    fs::remove_file(dir.path().join("rules/borrow-in-signatures.md")).expect("retire the rule");
    let out = relearn(dir.path(), &["verify", "--targets", "repo", "--out", "out"]);
    assert!(!out.status.success());
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), stderr(&out));
    assert!(said.contains("pass-by-value"), "{said}");
}

/// For the commands whose 1 is a finding, "nothing was read" is 2.
#[test]
fn a_run_that_could_not_read_its_input_is_not_a_finding() {
    let dir = corpus(&[("a.md", plain("a"))]);
    for args in [
        &["controls", "--map", "missing.toml"][..],
        &["budget", "--project", "missing", "--project-only"],
        &["installed", "--project", "missing"],
        &["loads", "--log", "missing.jsonl", "--since", "2026-12-01"],
    ] {
        let out = relearn(dir.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn prose_from_a_file_saved_on_windows_is_written_with_plain_line_ends() {
    let dir = corpus(&[]);
    fs::write(dir.path().join("inc.md"), "One.\r\nTwo.\r\n").expect("the incident");
    fs::write(dir.path().join("body.md"), BODY.replace('\n', "\r\n")).expect("the body");
    let out = relearn(
        dir.path(),
        &[
            "new",
            "--tag",
            "R:crlf",
            "--title",
            "T",
            "--error-class",
            "c",
            "--home",
            "global",
            "--on",
            "2026-12-23",
            "--incident-file",
            "inc.md",
            "--body-file",
            "body.md",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = fs::read_to_string(dir.path().join("rules/crlf.md")).expect("the rule");
    assert!(!text.contains("\\r") && !text.contains('\r'), "{text:?}");
}

/// `new` with every required field but the body, then `more`.
fn new_with(more: &[&'static str]) -> Vec<&'static str> {
    let mut args = vec![
        "new",
        "--tag",
        "R:first",
        "--title",
        "T",
        "--error-class",
        "c",
        "--home",
        "global",
        "--on",
        "2026-12-25",
        "--incident",
        "It happened.",
    ];
    args.extend(more);
    args
}

#[test]
fn a_projects_first_rule_makes_the_rules_folder() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let out = relearn(dir.path(), &new_with(&["--body", BODY]));
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(tree(dir.path()), ["rules/first.md"]);
    let checked = relearn(dir.path(), &["check"]);
    assert!(checked.status.success(), "{}", stderr(&checked));
}

#[test]
fn a_rule_that_is_not_written_makes_no_rules_folder() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let refused = relearn(dir.path(), &new_with(&[]));
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    let dry = relearn(dir.path(), &new_with(&["--body", BODY, "--dry-run"]));
    assert!(dry.status.success(), "{}", stderr(&dry));
    assert!(!dir.path().join("rules").exists());
}

/// The rule is still offered: a file somebody else left on the drive is not a
/// reason to refuse it. Until 2026-12-25 the file was passed over in silence, and
/// a tag that it held read as one the destination does not carry.
#[test]
fn a_file_the_destination_hides_is_told_to_whoever_publishes() {
    let mine = plain("a").replace(
        "incident = \"It happened.\"",
        "incident = \"It happened.\"\npublished_incident = \"A gate read nothing.\"",
    );
    let dir = corpus(&[("a.md", mine)]);
    fs::create_dir_all(dir.path().join("drive/odd.md")).expect("a folder named like a rule");
    let terms = format!("salt = 00ff\n6 {}\n", "0".repeat(64));
    fs::write(dir.path().join("terms"), terms).expect("the list");
    let out = relearn(
        dir.path(),
        &[
            "contribute",
            "--tag",
            "R:a",
            "--terms",
            "terms",
            "--version",
            "1",
            "--out",
            "drive",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        said.contains("1 file(s) in the destination could not be read") && said.contains("odd.md"),
        "{said}"
    );
}

/// A mistyped path that happens to exist, or rules one folder too deep, must not
/// read as a validated library. The commands that a new project runs before its
/// first rule keep working on an empty folder.
#[test]
fn a_folder_without_a_rule_is_unchecked_and_not_valid() {
    let dir = corpus(&[("notes.txt", "not a rule".to_owned())]);
    let deeper = dir.path().join("rules/more");
    fs::create_dir(&deeper).expect("a folder inside");
    fs::write(deeper.join("a.md"), plain("a")).expect("a rule too deep");
    let out = relearn(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("UNCHECKED"), "{}", stderr(&out));
    assert!(out.stdout.is_empty(), "nothing says ok");

    let listed = relearn(dir.path(), &["list"]);
    assert!(listed.status.success(), "{}", stderr(&listed));
}

#[test]
fn an_error_is_said_once() {
    let dir = corpus(&[]);
    let said = stderr(&relearn(dir.path(), &["check", "--rules", "missing"]));
    let error = said.lines().next().expect("an error line");
    for cause in said.lines().skip(1) {
        let cause = cause.trim_start().trim_start_matches("caused by: ");
        assert!(!error.contains(cause), "said twice: {said}");
    }
}

/// Two links back to the top: a walk that follows them visits 2^depth folders
/// before the path grows too long, so without the guard this does not end.
#[test]
fn a_link_back_to_a_folder_above_does_not_trap_the_walk() {
    let dir = corpus(&[("a.md", plain("a"))]);
    let layer = dir.path().join(".claude/rules");
    fs::create_dir_all(&layer).expect("the layer");
    fs::write(layer.join("mine.md"), "# Mine\n").expect("a rules file");
    link_dir(&layer, &layer.join("x"));
    link_dir(&layer, &layer.join("y"));
    fs::create_dir(dir.path().join("src")).expect("src");
    link_dir(&dir.path().join("src"), &dir.path().join("src/x"));
    link_dir(&dir.path().join("src"), &dir.path().join("src/y"));
    let out = relearn(
        dir.path(),
        &["budget", "--project", ".", "--project-only", "--as", "p"],
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(said.matches("mine.md").count(), 1, "{said}{}", stderr(&out));
    let out = relearn(dir.path(), &["installed", "--project", "."]);
    assert!(out.status.code().is_some(), "{}", stderr(&out));
}
