+++
tag = "R:a-closed-pipe-is-a-normal-end"
title = "End quietly when the reader of your output has gone"
error_class = "Writing results with println!, or treating every write error as a failure, so that `tool | head -1` ends in a panic, a bug report or a wrong exit code"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits clap 329fe4a2; helix 8702aaae; ruff 96e7f3f96, 90dc7438e; just d900192; bat a9b112b; fd 2ea23c0; hyperfine c0b3834; vector f2f39c0f9; deno da3c9ec69; rustup a91bc758 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::print_stdout + pack-test:held::output::run_tool", uncovered = "a `writeln!` whose BrokenPipe is reported as a failure", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Ten projects had fixed it. In deno the panic showed the text that asks people to report a bug."
+++

`println!` panics when the write fails. Rust programs ignore SIGPIPE, so a closed pipe does not end them as it
ends a C program. They see the error.

```rust
fn run() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for row in rows() { writeln!(out, "{row}")?; }
    out.flush()                                              // an error at the end is an error too
}
fn main() -> io::Result<()> {
    match run() {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}
```

With `| head -1` on Rust 1.96, a loop of `println!` panicked with `failed printing to stdout` and exit code
101. The program above printed one row and exited with 0.

* **Write results to a locked, buffered writer, and return its errors.** `println!` takes the lock and
  flushes on every line.
* **Handle `BrokenPipe` in one place, in `main`.** Other write errors, such as a full disk, still fail.
* **Call `flush` yourself.** When a `BufWriter` is dropped, it ignores the error.
* **Check the side paths**: `--help`, a list of themes, a second command, a progress bar. bat and ruff each
  had to fix one of those in a commit of its own.
* **Turn on `clippy::print_stdout`** in a command line tool, so that a new `println!` is a decision.
* **Test it**: start the program, read one line, close the pipe, and check the exit code.

Failure-mode check: **what does this program print, and what does it exit with, under `| head -1`?**
