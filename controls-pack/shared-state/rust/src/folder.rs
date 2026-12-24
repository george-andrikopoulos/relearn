//! `[R:a-path-prefix-ends-at-a-separator]`: whether a path lies in a folder, part by part. A side that is relative or
//! still holds `..` is refused, so the answer is about the real place. It reads no disk: a link is
//! `[R:a-file-tool-checks-the-path-after-its-links]`.
//!
//! ```
//! use house_types::folder::Folder;
//! # let root = if cfg!(windows) { "C:\\data\\tenant1" } else { "/data/tenant1" };
//! let mine = Folder::new(root).unwrap();                       // /data/tenant1
//! assert!(mine.holds(&format!("{root}/a")) && mine.holds(root));
//! assert!(!mine.holds(&format!("{root}234/a")));               // /data/tenant1234/a
//! assert!(!mine.holds(&format!("{root}/../other")));
//! assert!(Folder::new("").is_none());                          // an unset setting is not every path
//! ```
//! A folder is no text, so the first letters cannot be compared:
//! ```compile_fail,E0277
//! # use house_types::folder::Folder;
//! let folder = Folder::new("/data/tenant1").unwrap();
//! let inside = "/data/tenant1234/a".starts_with(folder);
//! ```
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder(PathBuf);

impl Folder {
    /// `None` when it is empty, relative, or holds `..`.
    #[must_use]
    pub fn new(path: impl AsRef<Path>) -> Option<Self> {
        let path = path.as_ref();
        is_clean(path).then(|| Self(path.to_owned()))
    }

    #[must_use]
    pub fn holds(&self, path: impl AsRef<Path>) -> bool {
        let path = path.as_ref();
        is_clean(path) && path.starts_with(&self.0)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

fn is_clean(path: &Path) -> bool {
    path.is_absolute() && path.components().all(|c| c != Component::ParentDir)
}
