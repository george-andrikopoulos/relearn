//! `[R:a-tool-name-is-short-and-unique]`: the only [`Name`] is one that [`Names`] gave out, so it fits the limit,
//! no other tool has it, and the server and the tool are looked up and never split out of it.
//!
//! ```
//! use agent_types::name::{Limit, Names};
//! let mut names = Names::new(Limit::new(64).unwrap());
//! let long = names.add("files", &"x".repeat(80)).unwrap();
//! let other = names.add("files", &("x".repeat(80) + "y")).unwrap();
//! assert!(long.as_str().len() <= 64 && long != other);
//! assert_eq!(names.find(other.as_str()).unwrap().0, "files");
//! assert!(names.add("files", &"x".repeat(80)).is_err());       // the same tool twice
//! ```
//! ```compile_fail,E0423
//! # use agent_types::name::Name;
//! let joined = Name(format!("{}__{}", "files", "read").into());
//! ```
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fmt, sync::Arc};

/// The longest name the model API takes. Never so short that the hash does not fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit(usize);

impl Limit {
    const HASH: usize = 9; // "_" and eight digits

    #[must_use]
    pub fn new(characters: usize) -> Option<Self> {
        (characters >= 2 * Self::HASH).then_some(Self(characters))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Name(Arc<str>);

impl Name {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Two tools would have this name.
#[derive(Debug, PartialEq, Eq)]
pub struct Taken(Arc<str>);

impl fmt::Display for Taken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "two tools have the name {}", self.0)
    }
}
impl std::error::Error for Taken {}

#[derive(Debug)]
pub struct Names {
    limit: Limit,
    known: BTreeMap<Arc<str>, (String, String)>,
}

impl Names {
    #[must_use]
    pub fn new(limit: Limit) -> Self {
        let known = BTreeMap::new();
        Self { limit, known }
    }

    /// The same name for the same pair, in every run.
    ///
    /// # Errors
    /// When another tool has the name already, or this one was added before.
    pub fn add(&mut self, server: &str, tool: &str) -> Result<Name, Taken> {
        let name: Arc<str> = short(server, tool, self.limit).into();
        if self.known.contains_key(&name) {
            return Err(Taken(name));
        }
        let pair = (server.to_owned(), tool.to_owned());
        self.known.insert(Arc::clone(&name), pair);
        Ok(Name(name))
    }

    /// The server and the tool of a name that the model sent.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<(&str, &str)> {
        self.known.get(name).map(|(s, t)| (s.as_str(), t.as_str()))
    }
}

fn short(server: &str, tool: &str, Limit(limit): Limit) -> String {
    let full = format!("{server}__{tool}");
    let is_safe = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if full.len() <= limit && full.chars().all(is_safe) && full.split("__").eq([server, tool]) {
        return full; // no other pair gives this text
    }
    let safe = full.chars().map(|c| if is_safe(c) { c } else { '_' });
    let mut hash = Sha256::new();
    hash.update((server.len() as u64).to_be_bytes()); // marks where the first part ends
    hash.update(server);
    hash.update(tool);
    let digest = hash.finalize();
    let digits = format!(
        "_{:08x}",
        u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]])
    );
    safe.take(limit - Limit::HASH)
        .chain(digits.chars())
        .collect()
}
