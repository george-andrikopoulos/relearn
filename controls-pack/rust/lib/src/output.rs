//! R:a-closed-pipe-is-a-normal-end.
use std::{
    io::{self, BufWriter, Write},
    process::ExitCode,
};

/// Runs a command line tool. A reader that went away is a normal end; any other error is printed and exits with 1.
#[must_use = "return it from main"]
pub fn run_tool(write_results: impl FnOnce(&mut dyn Write) -> io::Result<()>) -> ExitCode {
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
