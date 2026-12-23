//! R:a-string-is-cut-at-a-char-boundary, R:a-path-is-not-a-string, R:a-canonical-path-is-for-comparing.
use std::{
    io,
    path::{Path, PathBuf},
};

/// At most `max` bytes, always whole characters.
#[must_use]
pub fn cut(text: &str, max: usize) -> &str {
    text.get(..text.floor_char_boundary(max)).unwrap_or_default()
}

/// This path cannot be written as text.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{path:?} is not Unicode")]
pub struct NotUnicode {
    path: PathBuf,
}

/// The path as text, where text is really needed, such as JSON.
///
/// # Errors
/// When it is not Unicode: the error has the path in it.
pub fn path_text(path: &Path) -> Result<&str, NotUnicode> {
    #[expect(clippy::disallowed_methods, reason = "the one place, and it returns the error")]
    path.to_str().ok_or_else(|| NotUnicode { path: path.to_owned() })
}

/// Whether two names lead to one file. The canonical forms are compared here and never leave.
///
/// # Errors
/// When either does not exist.
pub fn same_file(a: &Path, b: &Path) -> io::Result<bool> {
    #[expect(clippy::disallowed_methods, reason = "the one place, for both sides")]
    Ok(a.canonicalize()? == b.canonicalize()?)
}
