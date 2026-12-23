use std::{ffi::OsStr, path::Path, process::Command};
pub fn run(tool: &mut Command, p: &Path) -> std::io::Result<std::process::Child> {
    tool.arg(p).spawn()
}
#[must_use]
pub fn name(p: &Path) -> Option<&OsStr> {
    p.file_name()
}
#[must_use]
pub fn count() -> usize {
    std::env::args_os().count()
}
/// # Errors
/// When the path is no text.
pub fn json(p: &Path) -> Result<String, held::text::NotUnicode> {
    held::text::path_text(p).map(str::to_owned)
}
