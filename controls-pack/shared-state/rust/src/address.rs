//! `[R:a-url-can-hold-a-password]`: an address with a key in it. What it prints is the scheme, the host and the port.
//! The user, the password, the path, the query and a text that does not parse are never printed.
//!
//! ```
//! use house_types::address::Address;
//! let db = Address::new("postgres://app:p@ss%zz@db.example:5432/shop?token=abc");
//! assert_eq!(db.to_string(), "postgres://db.example:5432");
//! assert_eq!(format!("{db:?}"), "postgres://db.example:5432");
//! assert_eq!(Address::new("https://:@PW\\@h.example").to_string(), "(an address that does not parse)");
//! assert_eq!(Address::new("app:p@ss").to_string(), "(an address that does not parse)");
//! ```
//! It is no text, so it does not go into a log or an error by accident:
//! ```compile_fail,E0308
//! # use house_types::address::Address;
//! fn log(line: &str) {}
//! log(&Address::new("postgres://app:pw@db.example/shop"));
//! ```
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// For the driver that connects. One name, so that every use can be listed.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    fn shown(&self) -> Option<(&str, &str)> {
        let (scheme, rest) = self.0.split_once("://")?;
        // The last `@` before the path: a password may hold one, and a `/`, `?` or `#` in it stops here, which
        // leaves a part of the password as the "host". A host has none of the characters that are refused below.
        let authority = rest.split(['/', '?', '#', '\\']).next()?;
        // So an `@` that is left behind means that the password ended the host too early, also when an earlier `@` is in it.
        let user_ended = !rest[authority.len()..].contains('@');
        let host = authority.rsplit('@').next()?;
        let of_a_host = |c: char| c.is_ascii_alphanumeric() || ".-:[]".contains(c);
        let named = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c));
        (named && user_ended && !host.is_empty() && host.chars().all(of_a_host))
            .then_some((scheme, host))
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.shown() {
            Some((scheme, host)) => write!(f, "{scheme}://{host}"),
            None => f.write_str("(an address that does not parse)"),
        }
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
