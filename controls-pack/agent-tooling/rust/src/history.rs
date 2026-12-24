//! `[R:a-tool-call-keeps-its-result]`: a call enters the history only together with its result, so no cut, no
//! summary and no saved session can hold half a pair.
//!
//! ```
//! use agent_types::{answer::{Answer, Clip}, history::{Call, History, Turn}};
//! let mut h = History::default();
//! h.push(Turn::User("what is here?".into()));
//! let call = Call::new("call-1", "list", serde_json::json!({}));
//! let worked = call.answered(Answer::done("a.txt", Clip::DEFAULT));
//! h.push(Turn::tools("I will look.", vec![worked]).unwrap());
//! assert_eq!(h.last(1).messages().len(), 2);     // the call, and its result with it
//! ```
//! A call alone does not go in:
//! ```compile_fail,E0308
//! # use agent_types::history::{Call, Turn};
//! let call = Call::new("call-1", "list", serde_json::json!({}));
//! let turn = Turn::tools("I will look.", vec![call]);
//! ```
//! One call has one result, because the answer takes the call:
//! ```compile_fail,E0382
//! # use agent_types::{answer::{Answer, Clip}, history::{Call, NotRun}};
//! let call = Call::new("call-1", "list", serde_json::json!({}));
//! let first = call.answered(Answer::done("a.txt", Clip::DEFAULT));
//! let second = call.not_run(NotRun::Refused);
//! ```
use crate::answer::{Answer, Clip};
use serde_json::{Value, json};

/// A tool call of the model that has no result yet. Turn it into an [`Exchange`].
#[derive(Debug)]
#[must_use = "a call without a result makes every later request invalid"]
pub struct Call {
    id: String,
    tool: String,
    arguments: Value,
}

/// Why a call has a result although the tool did not finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRun {
    Refused,
    StoppedByTheUser,
    OverTheLimit,
    BrokenArguments,
    ProcessEnded,
}

impl NotRun {
    fn text(self) -> &'static str {
        match self {
            Self::Refused => "Not run: the user refused this call.",
            Self::StoppedByTheUser => {
                "Stopped by the user before it finished. It may have run in part."
            }
            Self::OverTheLimit => "Not run: the limit for this session was reached.",
            Self::BrokenArguments => "Not run: the arguments did not arrive whole.",
            Self::ProcessEnded => {
                "The program ended before this call did. It may have run in part."
            }
        }
    }
}

impl Call {
    pub fn new(id: impl Into<String>, tool: impl Into<String>, arguments: Value) -> Self {
        Self {
            id: id.into(),
            tool: tool.into(),
            arguments,
        }
    }
    pub fn answered(self, answer: Answer) -> Exchange {
        Exchange { call: self, answer }
    }
    pub fn not_run(self, why: NotRun) -> Exchange {
        self.answered(Answer::failed(why.text(), Clip::DEFAULT))
    }
}

/// A call and its result, in one value.
#[derive(Debug)]
#[must_use]
pub struct Exchange {
    call: Call,
    answer: Answer,
}

#[derive(Debug)]
pub enum Turn {
    User(String),
    Model(String),
    Tools(ToolTurn),
}

/// What the model said, and every call it made in that message. Never empty.
#[derive(Debug)]
pub struct ToolTurn {
    said: String,
    exchanges: Vec<Exchange>,
}

impl Turn {
    /// `None` without a call: that is a [`Turn::Model`].
    #[must_use]
    pub fn tools(said: impl Into<String>, exchanges: Vec<Exchange>) -> Option<Self> {
        let said = said.into();
        (!exchanges.is_empty()).then_some(Self::Tools(ToolTurn { said, exchanges }))
    }
}

#[derive(Debug, Default)]
pub struct History(Vec<Turn>);

impl History {
    pub fn push(&mut self, turn: Turn) {
        self.0.push(turn);
    }

    /// The newest `keep` turns, in whole pairs whatever `keep` is.
    #[must_use]
    pub fn last(mut self, keep: usize) -> Self {
        let from = self.0.len().saturating_sub(keep);
        Self(self.0.split_off(from))
    }

    /// The Messages API form: one message with the calls, then one with all of their results.
    #[must_use]
    pub fn messages(&self) -> Vec<Value> {
        self.0.iter().flat_map(Turn::messages).collect()
    }
}

impl Turn {
    fn messages(&self) -> Vec<Value> {
        let turn = match self {
            Self::User(text) => return vec![json!({"role": "user", "content": text})],
            Self::Model(text) => return vec![json!({"role": "assistant", "content": text})],
            Self::Tools(turn) => turn,
        };
        let said = (!turn.said.is_empty()).then(|| json!({"type": "text", "text": turn.said}));
        let calls = turn.exchanges.iter().map(|e| {
            json!({"type": "tool_use", "id": e.call.id, "name": e.call.tool, "input": e.call.arguments})
        });
        let results = turn.exchanges.iter().map(|e| {
            json!({"type": "tool_result", "tool_use_id": e.call.id,
                   "is_error": e.answer.is_failure(), "content": e.answer.text()})
        });
        vec![
            json!({"role": "assistant", "content": said.into_iter().chain(calls).collect::<Vec<_>>()}),
            json!({"role": "user", "content": results.collect::<Vec<_>>()}),
        ]
    }
}
