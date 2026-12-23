+++
tag = "R:async-tests-run-on-paused-time"
title = "A test of timeouts and retries pauses the clock, and never sleeps for real"
error_class = "Testing time-dependent code with real sleeps chosen to be long enough, so that the suite is slow, fails on a busy machine, and passes by luck, or trusting a single-threaded test about code that runs on many threads"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-detector:ast-grep[real-sleep-in-a-test]", uncovered = "a real sleep in a test helper, and a race that one thread cannot show", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a test with `start_paused = true` slept for an hour in under a second of real time, and a paused test that waited for a real socket hit its timeout at once."
+++

```rust
#[tokio::test(start_paused = true)]
async fn gives_up_after_the_limit() {
    let started = tokio::time::Instant::now();
    let answer = lookup(&Silent).await;
    assert!(matches!(answer, Err(LookupError::TooSlow { .. })));
    assert_eq!(started.elapsed(), LOOKUP_LIMIT);
}
```

With the clock paused, time stands still while any task can run, and jumps to the next timer when all
are waiting. The test is exact and takes no time. It needs tokio's `test-util` feature, for tests only.

* **Use `tokio::time::Instant`** in the code under test. `std::time::Instant` is not paused.
* **Never wait for "long enough".** Wait for the event itself: a `oneshot`, a `Notify`, a joined
  handle. A `sleep` in a test is a guess about someone else's machine.
* **Do not pause the clock around real I/O.** While a socket is waited for, the runtime looks idle,
  so time jumps and the timeout fires. Use `tokio::io::duplex` or `tokio_test::io::Builder` instead.
* **`#[tokio::test]` runs on one thread.** Races between threads do not appear there. Use
  `flavor = "multi_thread"` for them, and `loom` for code that has its own atomics.
* **Test the cancelled path as well**: poll the future once, drop it, and check what is left
  (`[R:a-dropped-future-stops-at-its-await]`).

Failure-mode check, for each test with a duration in it: **would it still pass on a machine ten times
slower?**
