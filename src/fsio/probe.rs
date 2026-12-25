//! The reads `relearn probe` needs: a transcript, a results file, and a final
//! workspace compared against the fixture it started from.
//!
//! A probe run writes into temporary directories outside this repository; these
//! functions only read what the caller names on the command line.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::loops_back;

use crate::rule::WorkspaceChange;

/// Directories a workspace comparison never descends into: the arm's own
/// emitted layer (which the fixture never holds, so it would read as a change
/// in every WITH session), build output, and version control.
const NOT_THE_WORK: &[&str] = &[".claude", "target", ".git"];

/// Why a probe input could not be read.
#[derive(Debug, thiserror::Error)]
pub enum ProbeReadError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path} is not a directory")]
    NotADirectory { path: PathBuf },
}

/// Read a whole text file.
///
/// # Errors
/// [`ProbeReadError::Read`] naming the path.
pub fn read_text(path: &Path) -> Result<String, ProbeReadError> {
    fs::read_to_string(path).map_err(|source| ProbeReadError::Read {
        path: path.to_owned(),
        source,
    })
}

/// What a workspace holds at one path that is not a folder.
#[derive(PartialEq, Eq)]
enum Leaf {
    File(Vec<u8>),
    /// A link to something that is not there. The session left it, so it counts
    /// as a change, and it has no text for a clause to read.
    DanglingLink {
        to: PathBuf,
    },
}

/// Read one path. A link whose target is absent is a [`Leaf`]; one whose target
/// is there and cannot be read is an error, because its text is not known.
fn leaf(path: &Path) -> std::io::Result<Leaf> {
    fs::read(path).map(Leaf::File).or_else(|source| {
        // Asked of the target, not taken from the failed read: Windows answers a
        // read through a junction to nothing with "access is denied".
        let absent = fs::metadata(path)
            .is_err_and(|e| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory));
        match fs::read_link(path) {
            Ok(to) if absent => Ok(Leaf::DanglingLink { to }),
            Ok(_) | Err(_) => Err(source),
        }
    })
}

/// Every file and dangling link under `root`, by relative `/` path.
fn tree(root: &Path) -> Result<BTreeMap<String, Leaf>, ProbeReadError> {
    if !root.is_dir() {
        return Err(ProbeReadError::NotADirectory {
            path: root.to_owned(),
        });
    }
    let mut out = BTreeMap::new();
    let mut stack = vec![(root.to_owned(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let entries = fs::read_dir(&dir).map_err(|source| ProbeReadError::Read {
            path: dir.clone(), // allow:clone: the error owns the path it names, and `dir` is dropped with the frame
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| ProbeReadError::Read {
                path: dir.clone(), // allow:clone: as above, the error outlives the frame
                source,
            })?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if prefix.is_empty() {
                name.clone() // allow:clone: `name` is still needed for the skip test below
            } else {
                format!("{prefix}/{name}")
            };
            let path = entry.path();
            if path.is_dir() {
                let skipped = prefix.is_empty() && NOT_THE_WORK.contains(&name.as_str());
                if !skipped && !loops_back(&path) {
                    stack.push((path, rel));
                }
            } else {
                let leaf = leaf(&path).map_err(|source| ProbeReadError::Read {
                    path: path.clone(), // allow:clone: the error owns the path; `path` dies with the iteration
                    source,
                })?;
                out.insert(rel, leaf);
            }
        }
    }
    Ok(out)
}

/// Compare a session's final workspace with the fixture it started from.
/// `None` for the fixture is an empty start, so every file is new.
///
/// # Errors
/// [`ProbeReadError`] if either tree cannot be read.
pub fn workspace_change(
    fixture: Option<&Path>,
    workspace: &Path,
) -> Result<WorkspaceChange, ProbeReadError> {
    let before = match fixture {
        Some(f) => tree(f)?,
        None => BTreeMap::new(),
    };
    let after = tree(workspace)?;
    let mut changed: Vec<String> = after
        .iter()
        .filter(|(path, leaf)| before.get(*path) != Some(*leaf))
        .map(|(path, _)| path.clone()) // allow:clone: the change owns its paths, outliving both trees
        .collect();
    changed.extend(before.keys().filter(|p| !after.contains_key(*p)).cloned());
    changed.sort();
    let files = after
        .into_iter()
        .filter_map(|(path, leaf)| match leaf {
            Leaf::File(bytes) => Some((path, String::from_utf8_lossy(&bytes).into_owned())),
            Leaf::DanglingLink { .. } => None,
        })
        .collect();
    Ok(WorkspaceChange::new(changed, files))
}
