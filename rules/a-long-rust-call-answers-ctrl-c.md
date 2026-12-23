+++
tag = "R:a-long-rust-call-answers-ctrl-c"
title = "Check for signals in a long Rust call"
error_class = "Running a Rust call that takes seconds or waits on the network without calling `check_signals`, so that Ctrl-C does nothing until the call returns by itself"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-23"
origin = "codified"
source = "Commits polars f826c32da, ba37f1154; datafusion-python dc0d35a; redb fffa5fa; slint a47a293e; sail 7a80fc6b; and the design of watchfiles 5f6b76b -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[tokio::runtime::Runtime::block_on] + type:interruptible::wait_for + pack-test:extension::seconds_to_stop", uncovered = "a long loop or a wait inside another crate, in a call that the test does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it: polars, datafusion-python, redb and slint. watchfiles had it from its first Rust version. sail chose another way: it gave the signal back to the operating system, which ends the process."
+++

Python's signal handler only sets a flag. The exception is raised when the main thread runs Python code again,
and inside Rust it does not.

```rust
py.detach(|| RT.block_on(async {
    tokio::pin!(job);
    loop {
        match tokio::time::timeout(Duration::from_millis(100), &mut job).await {
            Ok(v) => return Ok(v),
            Err(_) => Python::attach(|py| py.check_signals())?,   // Err(KeyboardInterrupt)
        }
    }
}))
```

With Ctrl-C after 0.3 seconds of a 3 second call, this one stopped after 0.3. A call without the check
stopped after 3.0, attached or detached. `Python::detach` alone does not help.

* **Call `py.check_signals()?` in every loop that can run for a second**, about ten times a second and not on
  each item.
* **Wait in slices.** One `block_on` or `recv` without a limit cannot look at the flag.
* **Return the error as it is.** It is `KeyboardInterrupt`, or what the user's own handler raised.
* **Stop the work as well.** Drop the future or set a flag for the workers. Otherwise it goes on unseen.
* **Check on the main thread.** On another thread `check_signals` does nothing: the worker ran to its end.
* **Test it**: send the process SIGINT during the call and measure. In a shell's background job SIGINT is
  ignored, so set `signal.default_int_handler` first.

Failure-mode check: **if the user presses Ctrl-C one second into this call, when does it stop?**

Letting other threads run is `[R:detach-from-the-interpreter-for-long-rust-work]`.
