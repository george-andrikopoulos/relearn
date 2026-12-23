+++
tag = "R:an-exit-runs-no-destructor"
title = "Return an ExitCode from main: process::exit runs no destructor"
error_class = "Calling std::process::exit, or a library function that calls it, below main, so that no Drop runs and buffered output, temporary files and final reports are lost"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits tikv 074310981; delta 35ba0dc; sccache f40e872 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::exit + lint:clippy::disallowed_methods[R:an-exit-runs-no-destructor] + type:held::output::Exit", uncovered = "an exit inside a library that the list does not name", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Rust projects had fixed it. In tikv the control tool printed only part of its output."
+++

```rust
let mut w = BufWriter::new(File::create("out.txt")?);
w.write_all(b"hello")?;
std::process::exit(3);              // out.txt has 0 bytes

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); ExitCode::from(2) }
    }
}
```

The empty file was made on Rust 1.96.

* **Return from `main`.** By then everything in `run` has been dropped. `ExitCode::from(2)` carries any status
  up to 255.
* **Give the exit code a type**: an enum with one variant for each status, which `main` converts. Functions
  return it or an error, and none of them ends the process.
* **Look for exits in libraries.** clap's `parse()` and `Error::exit()` end the process. Call `try_parse()`,
  print the error, and return its `exit_code()`. sccache lost a profile through `--version`.
* **With tokio, a blocked thread holds up the return.** After a read of `tokio::io::stdin()` was given up,
  `main` returned only when the input closed, 4 s later. Drop your own values, then call
  `Runtime::shutdown_background`.
* **If an early exit cannot be avoided, flush first**: standard output, the log writer, and any guard of
  `tracing_appender`.
* **Forbid it with `clippy::exit`**, which is off by default. It allows the call in `main` itself.
* **A destructor is not a promise in any case.** A killed process runs none, so what must be on the disk is
  flushed and synced where it is written.

Failure-mode check, for each `exit`: **what is alive in the callers, and what does its `Drop` do?**

The Go form is `[R:a-fatal-log-runs-no-defer]`. With `panic = "abort"`, a panic skips every `Drop` too.
