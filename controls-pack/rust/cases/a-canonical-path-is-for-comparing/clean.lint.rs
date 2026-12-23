use std::path::{Path, PathBuf};
pub fn absolute(p: &Path) -> std::io::Result<PathBuf> {
    std::path::absolute(p)
}
pub fn unchanged(a: &Path, b: &Path) -> std::io::Result<bool> {
    held::text::same_file(a, b)
}
