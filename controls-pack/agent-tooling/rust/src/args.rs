//! `[R:a-tool-call-with-broken-arguments-does-not-run]`: a tool takes [`Whole<T>`], and that comes only from text
//! that arrived whole, parsed and fits `T`. There is no repair and no default.
//!
//! ```
//! use agent_types::args::{Refused, Stop, Whole};
//! #[derive(Debug, serde::Deserialize)]
//! #[serde(deny_unknown_fields)]
//! struct Remove { path: String, recursive: bool }
//! fn remove(args: Whole<Remove>) -> String { args.into_inner().path }
//!
//! let whole = r#"{"path": "/srv/app", "recursive": false}"#;
//! assert_eq!(remove(Whole::parse(whole, Stop::ToolUse).unwrap()), "/srv/app");
//! let parse = |text, stop| Whole::<Remove>::parse(text, stop).unwrap_err();
//! assert!(matches!(parse(&whole[..30], Stop::ToolUse), Refused::NotJson(_)));
//! assert!(matches!(parse(r#"{"path": "/srv/app"}"#, Stop::ToolUse), Refused::DoesNotFit(_)));
//! assert!(matches!(parse(whole, Stop::Other), Refused::CutOff));
//! ```
//! Arguments that somebody made up do not run a tool:
//! ```compile_fail,E0423
//! # use agent_types::args::Whole;
//! let made_up = Whole(serde_json::json!({}));
//! ```
//! ```compile_fail,E0277
//! # use agent_types::args::{Stop, Whole};
//! let made_up: Whole<serde_json::Value> = Whole::parse("{", Stop::ToolUse).unwrap_or_default();
//! ```
use serde::de::DeserializeOwned;
use std::fmt;

/// Why the model's message ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// The model ended the message to call its tools.
    ToolUse,
    /// The token limit, a refusal, a lost connection: the last call may be incomplete even where it parses.
    Other,
}

/// Arguments that arrived whole and fit the tool.
#[derive(Debug)]
pub struct Whole<T>(T);

/// The text goes back to the model as the result of that call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    CutOff,
    NotJson(String),
    DoesNotFit(String),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CutOff => f.write_str("Not run: your message ended before the arguments did."),
            Self::NotJson(e) => write!(f, "Not run: the arguments are not valid JSON: {e}"),
            Self::DoesNotFit(e) => write!(f, "Not run: the arguments do not fit this tool: {e}"),
        }
    }
}
impl std::error::Error for Refused {}

impl<T: DeserializeOwned> Whole<T> {
    /// An empty text is read as `{}`, which fits only a tool with no required parameter.
    ///
    /// # Errors
    /// When the message was cut off, the text is not JSON, or it does not fit `T`.
    pub fn parse(text: &str, stop: Stop) -> Result<Self, Refused> {
        if stop != Stop::ToolUse {
            return Err(Refused::CutOff);
        }
        let text = if text.trim().is_empty() { "{}" } else { text };
        serde_json::from_str(text).map(Self).map_err(|e| {
            if e.is_data() {
                Refused::DoesNotFit(e.to_string())
            } else {
                Refused::NotJson(e.to_string())
            }
        })
    }
}

impl<T> Whole<T> {
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}
