//! What more than one test file needs to run a shipped script.

use std::path::PathBuf;
use std::process::Command;

/// Git's own bash on Windows, the system one elsewhere: `bash` alone is WSL on
/// some machines.
pub(crate) fn bash() -> PathBuf {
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
