//! `[R:a-cloned-folder-is-not-trusted]`: only a [`Trusted`] folder gives out its settings, and it comes from the
//! user's answer about this full path and this content. `[R:a-file-tool-checks-the-path-after-its-links]`: a tool gets
//! the [`Dir`] and no path, so what a link or `..` leads to outside does not open.
//!
//! ```
//! use agent_types::folder::{Folder, Approvals};
//! # let d = std::env::temp_dir().join(format!("at-folder-{}", std::process::id()));
//! # std::fs::create_dir_all(&d)?; std::fs::write(d.join("hooks.json"), "{}")?;
//! let mut kept = Approvals::default();                          // the user's own file, not the project's
//! let question = Folder::open(&d, &["hooks.json", ".env"])?.check(&kept).unwrap_err();
//! assert_eq!(question.found(), ["hooks.json"]);
//! let trusted = question.yes(&mut kept);                        // the user said yes
//! assert_eq!(trusted.settings("hooks.json")?, "{}");
//! assert!(trusted.workspace().read("../anything").is_err());
//! std::fs::write(d.join("hooks.json"), "{\"run\": 1}")?;       // a pull brought a new hook
//! assert!(Folder::open(&d, &["hooks.json", ".env"])?.check(&kept).is_err());
//! # drop(trusted); std::fs::remove_dir_all(&d)?; // Windows keeps a folder that is open
//! # Ok::<(), std::io::Error>(())
//! ```
//! Reading settings before the question does not compile:
//! ```compile_fail,E0599
//! # use agent_types::folder::Folder;
//! let folder = Folder::open(".".as_ref(), &["hooks.json"])?;
//! let hooks = folder.settings("hooks.json")?;
//! # Ok::<(), std::io::Error>(())
//! ```
use cap_std::{ambient_authority, fs::Dir};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

/// A folder that nobody has answered for. The files that can run code or send data were read once, here.
#[derive(Debug)]
pub struct Folder {
    path: PathBuf,
    dir: Dir,
    held: Vec<(String, String)>,
}

/// What the user said yes to: one line for each folder and content. Store it with the user's own settings.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Approvals(BTreeSet<String>);

impl Approvals {
    #[must_use]
    pub fn from_lines(text: &str) -> Self {
        Self(text.lines().map(str::to_owned).collect())
    }
    #[must_use]
    pub fn to_lines(&self) -> String {
        self.0.iter().flat_map(|l| [l.as_str(), "\n"]).collect()
    }
}

/// The folder and what in it can run code, to show to the user.
#[derive(Debug)]
#[must_use]
pub struct Question(Folder);

/// The user has answered for this folder with this content, or nothing in it can run code.
#[derive(Debug)]
pub struct Trusted(Folder);

impl Folder {
    /// `can_run` lists every file that can run code, redirect traffic or instruct the model.
    ///
    /// # Errors
    /// When the folder cannot be opened, or one of the files cannot be read as text.
    pub fn open(path: &Path, can_run: &[&str]) -> io::Result<Self> {
        let path = path.canonicalize()?;
        let dir = Dir::open_ambient_dir(&path, ambient_authority())?;
        let mut held = Vec::new();
        for name in can_run {
            match dir.read_to_string(name) {
                Ok(text) => held.push(((*name).to_owned(), text)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(Self { path, dir, held })
    }

    /// The tools' files. A path that leads out of the folder does not open. Reading a file needs no trust.
    #[must_use]
    pub fn workspace(&self) -> &Dir {
        &self.dir
    }

    /// # Errors
    /// The question, when the user has not said yes to this folder with this content.
    pub fn check(self, kept: &Approvals) -> Result<Trusted, Question> {
        if self.held.is_empty() || kept.0.contains(&self.key()) {
            Ok(Trusted(self))
        } else {
            Err(Question(self))
        }
    }

    fn key(&self) -> String {
        let mut hash = Sha256::new();
        let path = self.path.as_os_str().as_encoded_bytes();
        let held = self
            .held
            .iter()
            .flat_map(|(n, t)| [n.as_bytes(), t.as_bytes()]);
        for part in std::iter::once(path).chain(held) {
            hash.update((part.len() as u64).to_be_bytes());
            hash.update(part);
        }
        format!("{:x}", hash.finalize())
    }
}

impl Question {
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.0.path
    }
    #[must_use]
    pub fn found(&self) -> Vec<&str> {
        self.0.held.iter().map(|(n, _)| n.as_str()).collect()
    }
    /// Call it with the user's answer only.
    pub fn yes(self, kept: &mut Approvals) -> Trusted {
        kept.0.insert(self.0.key());
        Trusted(self.0)
    }
}

impl Trusted {
    #[must_use]
    pub fn workspace(&self) -> &Dir {
        &self.0.dir
    }
    /// The text that the user approved, and not what the file holds now.
    ///
    /// # Errors
    /// `NotFound` when the file was not there, or is not on the list of [`Folder::open`].
    pub fn settings(&self, name: &str) -> io::Result<&str> {
        let held = self.0.held.iter().find(|(n, _)| n == name);
        held.map(|(_, t)| t.as_str())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}
