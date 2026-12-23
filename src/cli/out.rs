//! Standard output for the command line, with one answer to a closed pipe.
//!
//! `println!` panics when the reader has gone, so `relearn list | head -1` could
//! end with a panic and exit code 101. `[R:a-closed-pipe-is-a-normal-end]`
//!
//! **Must NOT:** end the process. A command whose reader has gone still finishes
//! and exits with its own verdict; only the text is dropped.

use std::fmt::Arguments;
use std::io::{self, ErrorKind, Write};

/// Write to standard output, dropping the text when the reader has closed the
/// pipe. Any other failure, such as a full disk, stops the program as `println!` does.
pub(super) fn write(text: Arguments<'_>) {
    if let Err(error) = to(&mut io::stdout().lock(), text) {
        panic!("failed printing to stdout: {error}");
    }
}

fn to(sink: &mut impl Write, text: Arguments<'_>) -> io::Result<()> {
    match sink.write_fmt(text) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

/// `println!` for this module tree; see [`write`].
macro_rules! outln {
    () => { $crate::cli::out::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::cli::out::write(format_args!("{}\n", format_args!($($arg)*))) };
}

/// `print!` for this module tree; see [`write`].
macro_rules! out {
    ($($arg:tt)*) => { $crate::cli::out::write(format_args!($($arg)*)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Failing(ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_closed_pipe_is_a_normal_end_and_a_full_disk_is_not() {
        assert!(to(&mut Failing(ErrorKind::BrokenPipe), format_args!("x")).is_ok());
        assert!(to(&mut Failing(ErrorKind::StorageFull), format_args!("x")).is_err());
    }
}
