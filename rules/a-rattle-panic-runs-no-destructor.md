+++
tag = "R:a-rattle-panic-runs-no-destructor"
title = "A panic kills the process without unwinding: nothing that must happen may live only in a destructor"
error_class = "Porting Rust code that relies on unwinding -- a guard's `Drop` that removes a temporary file, flushes a buffer or restores the terminal, a server that isolates a request with `catch_unwind`, a supervisor that restarts a panicked thread from its `join` result -- into a language where one panic on any thread ends the process at once, often with no message"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Panics abort, Threads) and rattle/docs/REFERENCE.md (A panic aborts) -- read 2026-12-21"
status = { kind = "partial", by = "compiler:the prover, #![never_panics] + pack-detector:rattle_gate.py roots", uncovered = "whether outside state survives a death without destructors", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. Cleanup written in a destructor behaves as expected until the first panic, which is when it was needed. The signal the process dies by, SIGILL, reads like a miscompilation to anyone who does not know."
+++

There is no unwinding in Rattle. A panic, on any thread, ends the **process** by `SIGILL`, and no
destructor runs.

* **Return a `Result` for anything a caller could handle.** A panic cannot be caught anywhere, so one
  bad request takes every other one with it.
* **Mark code `#[never_panics]`** where an abort is unacceptable, and `#![never_panics]` for a crate.
  It is a proof, so it replaces the review comment asking whether a line can panic.
* **Make external state safe against sudden death**, not tidied by `Drop`: write to a temporary name
  and rename, make startup clean what the last run left, and let the peer time a lease out. A power
  cut needs the same.
* **Isolate with a process**, supervised from outside, where Rust would isolate with a thread and
  `catch_unwind`. Neither `lock()` nor `join()` returns a panic to unwrap.
* **Expect silence.** `panic!` and `assert!` print a message only in an unconfined crate, generally
  one in the Rust dialect, and `#[unconfined]` on `main` does not make a crate one. Record what
  matters before the point of failure, and read `SIGILL` as a panic in the runbook.
* **`#[test]` functions are proved too** and inherit `#![total]`; a test that asserts needs
  `#[partial]`.

Failure-mode check, for each destructor: **if the process vanished on the line before it, what stays
wrong, and who repairs it?**
