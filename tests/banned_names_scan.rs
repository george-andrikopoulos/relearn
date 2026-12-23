//! `scripts/no-banned-names.sh` over a tree that holds a name: it fails, and it
//! does not print the name, wherever the name sits (`[R:report-the-hit-not-the-match]`).
//! Until 2026-12-23 it printed a file or a folder at the root whose own name was
//! the hit, and the path of a file inside such a folder.
//!
//! The name here is invented, and the list is made for the test. The script runs
//! in the `bash` that git ships, because `bash` alone is WSL on some machines.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

const NAME: &str = "zorgon";

/// Git's own bash on Windows, the system one elsewhere.
fn bash() -> PathBuf {
    if !cfg!(windows) {
        return PathBuf::from("bash");
    }
    let out = Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git runs");
    let exec = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    exec.ancestors()
        .map(|dir| dir.join("bin/bash.exe"))
        .find(|bash| bash.is_file())
        .expect("git for Windows ships a bash")
}

/// Run the scan over a tree holding `files`; its exit code and all it printed.
fn scan(files: &[&str]) -> (i32, String) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let root = dir.path().join("tree");
    fs::create_dir_all(root.join("scripts")).expect("the scripts folder");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/no-banned-names.sh");
    fs::copy(script, root.join("scripts/no-banned-names.sh")).expect("the script");
    for file in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().expect("a parent")).expect("the folders");
        fs::write(path, format!("a line about {NAME}\n")).expect("the file");
    }
    let digest = Sha256::new()
        .chain_update([0u8, 0xff])
        .chain_update(NAME)
        .finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let terms = dir.path().join("terms");
    fs::write(&terms, format!("salt = 00ff\n{} {hex}\n", NAME.len())).expect("the list");
    let out = Command::new(bash())
        .current_dir(&root)
        .arg("scripts/no-banned-names.sh")
        .env("BANNED_TERMS_FILE", &terms)
        .output()
        .expect("bash runs");
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.code().expect("an exit code"), text)
}

#[test]
fn a_hit_is_reported_and_the_name_is_not() {
    for files in [
        &["notes.md"][..],
        &["zorgon.md"],
        &["zorgon/inner.txt"],
        &["docs/zorgon/deep/inner.txt"],
        &["docs/zorgon/zorgon.md"],
    ] {
        let (code, text) = scan(files);
        assert_eq!(code, 1, "{files:?}: {text}");
        assert!(!text.contains(NAME), "{files:?} is printed: {text}");
    }
}

#[test]
fn the_place_of_a_hit_is_still_given() {
    let (_, text) = scan(&["docs/notes.md"]);
    assert!(text.contains("docs/notes.md"), "{text}");
}
