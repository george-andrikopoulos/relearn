use std::path::{Path, PathBuf};
#[must_use]
pub fn library(name: &str) -> PathBuf {
    Path::new(name).with_extension("so") //~ clippy::disallowed_methods
}
pub fn cached(path: &mut PathBuf) -> bool {
    path.set_extension("json") //~ clippy::disallowed_methods
}
#[must_use]
pub fn all(names: &[&Path]) -> Vec<PathBuf> {
    names.iter().zip(["a"]).map(|(n, e)| Path::with_extension(n, e)).collect() //~ clippy::disallowed_methods
}
