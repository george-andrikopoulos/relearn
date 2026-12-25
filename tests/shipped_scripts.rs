//! Scripts this repository ships, run as the person who copied them runs them.
//!
//! Each case is a fix that was made from reading and had no test of its own.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::bash;

fn shipped(script: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(script)
}

/// Without `npm ci` nothing of the web pack ran. That is not a failed rule: until
/// 2026-12-24 it printed FAIL and exited 1. Where node is missing or old, the
/// answer is the same one for another reason.
#[test]
fn the_web_pack_without_its_packages_is_unchecked_and_not_failed() {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::copy(
        shipped("controls-pack/web/run.sh"),
        dir.path().join("run.sh"),
    )
    .expect("the script");
    let out = Command::new(bash())
        .current_dir(dir.path())
        .arg("run.sh")
        .output()
        .expect("bash runs");
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(said.starts_with("UNCHECKED: "), "{said}");
}

/// Git, or a script that calls it, in `repo` and nowhere else: a push from a
/// linked worktree exports `GIT_DIR`, which would name the repository pushed.
fn in_repo(program: impl AsRef<std::ffi::OsStr>, repo: &Path) -> Command {
    let listed = Command::new("git")
        .args(["rev-parse", "--local-env-vars"])
        .output()
        .expect("git runs");
    let mut command = Command::new(program);
    command
        .current_dir(repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", repo.join("no-such-config"));
    for name in String::from_utf8_lossy(&listed.stdout).lines() {
        command.env_remove(name);
    }
    command
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = in_repo("git", repo).args(args).output().expect("git runs");
    let error = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "git {args:?}: {error}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A link that becomes a file is a type change to git, neither added nor
/// modified, and its content is all new. The index is written directly, so the
/// case needs no right to make a link.
#[test]
fn a_link_that_becomes_a_file_is_read_by_the_commit_dispatcher() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let repo = dir.path();
    git(repo, &["init", "-q"]);
    fs::write(repo.join("target"), "docs/FEATURES.md").expect("the link's target");
    fs::write(
        repo.join("ledger"),
        "# Features\n\n### Gizmos render\nWhat: a gizmo renders.\n",
    )
    .expect("an entry that names no artefact");
    let stage = |mode: &str, content: &str| {
        let id = git(repo, &["hash-object", "-w", "--no-filters", content]);
        let entry = format!("{mode},{id},FEATURES.md");
        git(repo, &["update-index", "--add", "--cacheinfo", &entry]);
    };
    stage("120000", "target");
    git(
        repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "-m",
            "a link",
        ],
    );
    stage("100644", "ledger");
    assert_eq!(
        git(repo, &["diff", "--cached", "--name-status"]),
        "T\tFEATURES.md",
        "the case is a type change"
    );

    let out = in_repo(bash(), repo)
        .arg(shipped("repo-pack/gates/relearn-pre-commit.sh"))
        .arg("ledger-entry-names-artefact")
        .output()
        .expect("bash runs");
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("BLOCKED"), "{said}");
}
