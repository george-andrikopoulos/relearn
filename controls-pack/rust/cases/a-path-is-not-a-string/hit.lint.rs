use std::{ffi::OsStr, path::Path, process::Command};
pub fn run(tool: &mut Command, p: &Path) {
    tool.arg(p.to_string_lossy().as_ref()); //~ clippy::disallowed_methods unused_results
}
#[must_use]
pub fn name(p: &Path) -> Option<&str> {
    p.file_name().and_then(OsStr::to_str) //~ clippy::disallowed_methods
}
#[must_use]
pub fn count() -> usize {
    std::env::args().count() //~ clippy::disallowed_methods
}
#[must_use]
pub fn home() -> bool {
    std::env::vars().any(|(key, _)| key == "HOME") //~ clippy::disallowed_methods
}
