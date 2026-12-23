use std::path::{Path, PathBuf};
pub fn absolute(p: &Path) -> std::io::Result<PathBuf> {
    p.canonicalize() //~ clippy::disallowed_methods
}
pub fn all(paths: &[&Path]) -> Vec<std::io::Result<PathBuf>> {
    paths.iter().map(std::fs::canonicalize).collect() //~ clippy::disallowed_methods
}
