//! `[R:an-approval-covers-every-command-in-the-text]`: only [`Approved`] starts, and it is one program with a list of
//! arguments, never a text for a shell. `[R:a-stopped-command-takes-its-children]`: it starts as a [`Group`], which is
//! stopped whole, also when it is dropped.
//!
//! ```
//! use agent_types::command::{Allow, Verdict};
//! let allow = Allow::default().command(&["git", "status"], &["--short"]).command(&["ls"], &["-l", "-a"]);
//! assert!(matches!(allow.judge("git status --short"), Verdict::Run(_)));
//! for line in ["git status && rm -r x", "git status \nrm -r x", "ls $(rm -r x)", "ls > /etc/x", "PATH=. ls",
//!              "ls -R", "git statusx", "bash -c ls", ""] {
//!     assert!(matches!(allow.judge(line), Verdict::Ask(_)), "{line}");
//! }
//! ```
//! A line that nobody judged does not start:
//! ```compile_fail,E0308
//! # use agent_types::command::Approved;
//! fn run(command: Approved) { let _ = command.start(); }
//! run("git status && rm -r x");
//! ```
//! ```compile_fail,E0451
//! # use agent_types::command::Approved;
//! let made_up = Approved { words: vec!["rm".into()] };
//! ```
use process_wrap::std::{ChildWrapper, CommandWrap};
use std::{
    io,
    process::{ExitStatus, Stdio},
    time::{Duration, Instant},
};

/// One program and its arguments, which the user allowed or said yes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approved {
    words: Vec<String>, // never empty
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Verdict {
    Run(Approved),
    /// The line to show to the user, exactly as it was given.
    Ask(String),
}

/// The commands that run without a question: the first words, and the options that may follow.
#[derive(Debug, Default, Clone)]
pub struct Allow(Vec<Entry>);

#[derive(Debug, Clone)]
struct Entry {
    words: Vec<String>,
    options: Vec<String>,
}

impl Allow {
    /// Any other option leads to the question: `git diff --output=f` writes a file.
    #[must_use]
    pub fn command(mut self, words: &[&str], options: &[&str]) -> Self {
        let own = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect();
        if !words.is_empty() {
            self.0.push(Entry {
                words: own(words),
                options: own(options),
            });
        }
        self
    }

    pub fn judge(&self, line: &str) -> Verdict {
        match plain_words(line) {
            Some(words) if self.0.iter().any(|e| e.allows(&words)) => {
                Verdict::Run(Approved { words })
            }
            _ => Verdict::Ask(line.to_owned()),
        }
    }
}

impl Entry {
    fn allows(&self, words: &[String]) -> bool {
        words
            .strip_prefix(self.words.as_slice())
            .is_some_and(|rest| {
                rest.iter()
                    .all(|w| !w.starts_with('-') || self.options.contains(w))
            })
    }
}

/// The words of a line in which no character has a meaning of its own to a shell. Every other line leads to the
/// question: a quote, an operator, a newline, an expansion, a pattern, an assignment.
fn plain_words(line: &str) -> Option<Vec<String>> {
    let plain = |c: char| c.is_ascii_alphanumeric() || " _-./:,+@=".contains(c);
    let words = line.split(' ').filter(|w| !w.is_empty());
    let words: Vec<String> = words.map(str::to_owned).collect();
    let assigns = words.first().is_some_and(|w| w.contains('='));
    (line.chars().all(plain) && !assigns).then_some(words)
}

impl Approved {
    /// The user read these words, one by one, and said yes. `None` without a program.
    #[must_use]
    pub fn by_the_user(words: Vec<String>) -> Option<Self> {
        (!words.is_empty()).then_some(Self { words })
    }

    /// Starts it without a shell, in a group of its own. Its output is a pipe, never this program's.
    ///
    /// # Errors
    /// When the program cannot be started.
    pub fn start(&self) -> io::Result<Group> {
        let mut command = CommandWrap::with_new(&self.words[0], |c| {
            c.args(&self.words[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        });
        #[cfg(unix)]
        command.wrap(process_wrap::std::ProcessGroup::leader());
        #[cfg(windows)]
        command.wrap(process_wrap::std::JobObject);
        let child = command.spawn()?;
        Ok(Group { child })
    }
}

/// A started command with every program it started. Dropping it stops them all.
#[derive(Debug)]
#[must_use = "dropping it stops the command"]
pub struct Group {
    child: Box<dyn ChildWrapper>,
}

impl Group {
    /// Waits for its end, at most `limit`, and stops the whole group then. `None` when it was stopped.
    ///
    /// # Errors
    /// When the system cannot say how it ended.
    pub fn finish(mut self, limit: Duration) -> io::Result<Option<ExitStatus>> {
        let start = Instant::now();
        while start.elapsed() < limit {
            if let Some(end) = self.child.try_wait()? {
                return Ok(Some(end));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(None) // the drop stops the group
    }

    /// Its pipes. Read both while it runs, or it stops when one is full.
    pub fn child(&mut self) -> &mut dyn ChildWrapper {
        self.child.as_mut()
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        // It may have ended already, and a drop has nobody to tell. `kill` signals the group, then waits.
        drop(self.child.kill());
    }
}
