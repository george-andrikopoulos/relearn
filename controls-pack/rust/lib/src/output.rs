//! R:a-closed-pipe-is-a-normal-end, R:an-exit-runs-no-destructor.
use std::{
    io::{self, BufWriter, Write},
    process::{ExitCode, Termination},
};

/// Runs a command line tool. A reader that went away is a normal end; any other error is printed and exits with 1.
#[must_use = "return it from main"]
pub fn run_tool(write_results: impl FnOnce(&mut dyn Write) -> io::Result<()>) -> ExitCode {
    #[expect(clippy::disallowed_methods, reason = "it is flushed on the next line, and after an error the end is lost")]
    let mut out = BufWriter::new(io::stdout().lock());
    match write_results(&mut out).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// How the program ends. A function returns it, or an error; `main` returns it too, so every `Drop` below has run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "return it from main"]
pub enum Exit {
    /// 0.
    Done,
    /// 1.
    Failed,
    /// 2: the caller asked for something that does not exist.
    Usage,
}
impl Termination for Exit {
    fn report(self) -> ExitCode {
        match self {
            Self::Done => ExitCode::SUCCESS,
            Self::Failed => ExitCode::from(1),
            Self::Usage => ExitCode::from(2),
        }
    }
}
