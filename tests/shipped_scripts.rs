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
