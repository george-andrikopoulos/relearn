//! A tracked hook without the executable bit is skipped by git on Linux and
//! macOS, with a hint and no failure: the push goes out ungated. `pre-push` was
//! tracked 100644 until 2026-12-23. Windows ignores the bit, so nothing on the
//! machine that wrote it could show this. The index is read rather than the
//! disk, because the index is what a clone gets.

use std::path::Path;
use std::process::Command;

#[test]
fn every_hook_and_script_is_tracked_executable() {
    let out = Command::new("git")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .args(["ls-files", "-s", "--", ".githooks", "scripts"])
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git ls-files failed");
    let listed = String::from_utf8_lossy(&out.stdout).into_owned();
    let files: Vec<&str> = listed.lines().collect();
    for hook in ["pre-commit", "commit-msg", "pre-push"] {
        let path = format!("\t.githooks/{hook}");
        if Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".githooks")
            .join(hook)
            .exists()
        {
            assert!(
                files.iter().any(|f| f.ends_with(&path)),
                "{hook} is not tracked"
            );
        }
    }
    let plain: Vec<&&str> = files
        .iter()
        .filter(|f| f.contains(".githooks/") || f.ends_with(".sh"))
        .filter(|f| !f.starts_with("100755 "))
        .collect();
    assert!(!files.is_empty(), "no script is tracked");
    assert!(
        plain.is_empty(),
        "not executable; run `git update-index --chmod=+x <file>`: {plain:#?}"
    );
}
