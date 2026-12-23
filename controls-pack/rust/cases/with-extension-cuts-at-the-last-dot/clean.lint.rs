use std::path::{Path, PathBuf};
#[must_use]
pub fn library(name: &str) -> PathBuf {
    Path::new(name).with_added_extension("so")
}
#[must_use]
pub fn dependencies(source: &Path) -> PathBuf {
    #[expect(clippy::disallowed_methods, reason = "it ends in .rs: the caller filtered on that")]
    source.with_extension("d")
}
