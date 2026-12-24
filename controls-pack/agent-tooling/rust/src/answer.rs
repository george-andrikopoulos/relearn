//! `[R:a-tools-failure-goes-back-to-the-model]` and `[R:a-tool-answer-has-a-size-limit]`: a tool can only return an
//! [`Answer`], an answer says whether it failed, and its text went through a [`Clip`].
//!
//! ```
//! use agent_types::answer::{Answer, Clip, Heard};
//! fn read(path: &str) -> Answer {
//!     if path == "src/main.rs" { return Answer::done("fn main() {}", Clip::DEFAULT); }
//!     Answer::failed(format!("No file {path}. Did you mean src/main.rs?"), Clip::DEFAULT)
//! }
//! let wire = read("src/man.rs").to_mcp();
//! assert_eq!(wire["isError"], true);
//! match Heard::from_mcp(&wire) {               // the client must look at the mark to get the text
//!     Heard::Failed(text) => assert!(text.starts_with("No file")),
//!     Heard::Done(_) | Heard::NoResult => unreachable!(),
//! }
//! ```
//! A text that nobody measured is no answer:
//! ```compile_fail,E0308
//! # use agent_types::answer::Answer;
//! fn tool() -> Answer { "x".repeat(9_000_000) }
//! ```
//! Nor is an error that the protocol would carry past the model:
//! ```compile_fail,E0277
//! # use agent_types::answer::{Answer, Clip};
//! fn tool() -> Answer { let n: u8 = "300".parse()?; Answer::done(n.to_string(), Clip::DEFAULT) }
//! ```
//! Reading the content without the mark does not compile:
//! ```compile_fail,E0609
//! # use agent_types::answer::Heard;
//! let content = Heard::from_mcp(&serde_json::json!({})).content;
//! ```
use serde_json::{Value, json};

/// How much one answer may hold. `bytes` counts the JSON text, which is what is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    lines: usize,
    bytes: usize,
}

impl Clip {
    pub const DEFAULT: Self = Self {
        lines: 2_000,
        bytes: 50_000,
    };
    /// Room for the line that says what is missing.
    const NOTICE: usize = 200;

    /// `None` when there is no room for a start, an end and the notice.
    #[must_use]
    pub fn new(lines: usize, bytes: usize) -> Option<Self> {
        (lines >= 3 && bytes >= 2 * Self::NOTICE).then_some(Self { lines, bytes })
    }

    /// The whole text, or its start and its end with a line between them that says what is missing.
    #[must_use]
    pub fn apply(self, text: &str) -> String {
        let lines = text.lines().count();
        if lines <= self.lines && text.chars().map(cost).sum::<usize>() <= self.bytes {
            return text.to_owned();
        }
        let (room, half) = ((self.bytes - Self::NOTICE) / 2, (self.lines - 1) / 2);
        let head = fits(text.chars(), room, half);
        let tail = fits(text[head..].chars().rev(), room, half);
        let (first, last) = (&text[..head], &text[text.len() - tail..]);
        let (left_out, all) = (text.len() - head - tail, text.len());
        format!(
            "{first}\n[truncated: {left_out} of {all} bytes left out here. Ask for a part of it.]\n{last}"
        )
    }
}

/// How many bytes of text, from one end, fit both limits. Never half a character.
fn fits(chars: impl Iterator<Item = char>, mut room: usize, mut lines: usize) -> usize {
    let mut len = 0;
    for c in chars {
        let ends_a_line = usize::from(c == '\n');
        if cost(c) > room || ends_a_line >= lines {
            break;
        }
        room -= cost(c);
        lines -= ends_a_line;
        len += c.len_utf8();
    }
    len
}

/// What one character costs in a JSON string.
fn cost(c: char) -> usize {
    match c {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        '\0'..='\u{1f}' => 6,
        _ => c.len_utf8(),
    }
}

/// What a tool returns.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Answer {
    text: String,
    end: End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Done,
    Failed,
}

impl Answer {
    pub fn done(text: impl AsRef<str>, clip: Clip) -> Self {
        Self {
            text: clip.apply(text.as_ref()),
            end: End::Done,
        }
    }
    /// Say what was wrong and what would be accepted. The cause for the log does not belong here.
    pub fn failed(text: impl AsRef<str>, clip: Clip) -> Self {
        Self {
            text: clip.apply(text.as_ref()),
            end: End::Failed,
        }
    }
    #[must_use]
    pub fn is_failure(&self) -> bool {
        self.end == End::Failed
    }
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
    /// The result of `tools/call`.
    #[must_use]
    pub fn to_mcp(&self) -> Value {
        json!({"isError": self.is_failure(), "content": [{"type": "text", "text": self.text}]})
    }
}

/// What a client heard. The text is inside the mark, so it cannot be read without it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Heard {
    Done(String),
    Failed(String),
    /// No content at all: a broken answer is not a success.
    NoResult,
}

impl Heard {
    pub fn from_mcp(result: &Value) -> Self {
        let Some(parts) = result.get("content").and_then(Value::as_array) else {
            return Self::NoResult;
        };
        let texts = parts.iter().filter_map(|p| p.get("text")?.as_str());
        let text = texts.collect::<Vec<_>>().join("\n");
        match result.get("isError") {
            Some(Value::Bool(false)) | None => Self::Done(text),
            Some(_) => Self::Failed(text),
        }
    }
}
