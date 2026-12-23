//! `[R:report-the-hit-not-the-match]`: what a search found goes in, and only its place, count and
//! length can come out. There is no way back to the text.
//!
//! ```
//! use house_types::finding::Finding;
//! let f = Finding::new("conf/app.xml", 12, "k3Jq9-secret");
//! assert_eq!(f.to_string(), "conf/app.xml:12: 12 bytes");
//! ```
use std::fmt;

/// A value that must not be shown. It has no `Debug` and no `Display`.
pub struct Secret(String);

impl Secret {
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// For the call that needs it. One name, so that every use can be listed.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// One hit. The matched text is not in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    place: Place,
    line: usize,
    bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Path(String),
    /// The path holds the match itself, so only its depth is safe.
    PathHoldsTheMatch {
        depth: usize,
    },
}

impl Finding {
    #[must_use]
    pub fn new(path: &str, line: usize, matched: &str) -> Self {
        let holds = !matched.is_empty() && path.to_lowercase().contains(&matched.to_lowercase());
        let place = if holds {
            Place::PathHoldsTheMatch {
                depth: path.split(['/', '\\']).count(),
            }
        } else {
            Place::Path(path.to_owned())
        };
        Self {
            place,
            line,
            bytes: matched.len(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.place {
            Place::Path(p) => write!(f, "{p}")?,
            Place::PathHoldsTheMatch { depth } => write!(f, "(in the path itself, depth {depth})")?,
        }
        write!(f, ":{}: {} bytes", self.line, self.bytes)
    }
}
