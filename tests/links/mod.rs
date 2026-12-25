//! A directory link a test can make on every platform.

use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;

/// A directory link to `target` at `link`: a symlink, or on Windows a junction,
/// which needs no privilege.
pub(crate) fn link_dir(target: &Path, link: &Path) {
    // `mklink` reads a `/` inside a path as a switch.
    let target: PathBuf = target.components().collect();
    let link: PathBuf = link.components().collect();
    let (target, link) = (target.as_path(), link.as_path());
    #[cfg(windows)]
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|out| out.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link).is_ok();
    assert!(
        made,
        "could not link {} to {}",
        link.display(),
        target.display()
    );
}
