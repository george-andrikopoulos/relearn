+++
tag = "R:a-panic-stays-inside-its-package"
title = "Return errors across package boundaries; a panic is for broken invariants, and is recovered only where a goroutine starts"
error_class = "Using `panic` to report an expected failure -- bad input, a missing file, a refused request -- so callers must know to recover from a library that should have returned an error; or relying on a recover that is in a different goroutine from the panic, so the panic kills the whole process; or recovering everything and continuing, so a corrupted state keeps serving"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:forbidigo + type:held.Run + lint:relearnvet/recoverdrop", uncovered = "a panic from an index, a nil map or a nil pointer, and state left broken after a recover", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. `panic` looks like an exception to anyone arriving from Java or Python, and the comparison fails on the point that matters: a panic in any goroutine with no recover of its own terminates every goroutine in the process, including the ones handling other users' requests."
+++

Go reports expected failures as values. A panic means the program has reached a state it cannot
reason about — an index out of range, a nil map write, a broken invariant — and it unwinds only
its own goroutine; if nothing in that goroutine recovers, **the process exits**.

* **A library returns errors.** An exported function panics only on programmer error that no
  caller could handle — and a `MustX` variant (`regexp.MustCompile`) is for constants known at
  initialisation, never for runtime input. `[R:no-unwrap-in-production]` is the same line in
  Rust.
* **`recover` works only in a deferred function in the panicking goroutine.** A recover in
  `main` or in the function that started a goroutine does not protect it. A goroutine that must
  survive bad input recovers at its own top level and turns the panic into an error with the
  stack (`runtime/debug.Stack()`).
* **`net/http` recovers a handler's panic**, logs it and drops the connection; it does not
  recover a goroutine the handler starts (`[R:every-goroutine-has-a-way-to-stop]`).
* **Recover at a boundary, then decide.** Converting a panic to an error is right where a
  request ends and its state is discarded; recovering inside shared state and carrying on keeps
  serving from whatever the panic left half-written.
* **Some failures cannot be recovered at all**: concurrent map writes and out-of-memory are
  fatal errors, not panics (`[R:shared-state-is-locked-or-owned]`).

`[R:a-panic-never-crosses-into-python]` is the same boundary for PyO3.

Failure-mode check, for every `panic` and every `go` statement: **if this panics in production,
which goroutine recovers it — or does the process exit?**
