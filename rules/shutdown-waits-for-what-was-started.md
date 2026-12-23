+++
tag = "R:shutdown-waits-for-what-was-started"
title = "Shutdown is a request that every task hears and a wait for them to finish, with a limit"
error_class = "Ending a service by returning from `main` or by letting the signal kill it, so that tasks are dropped at whatever `.await` they had reached, or listening for Ctrl-C only, when a container or systemd sends SIGTERM"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[tokio::signal::ctrl_c] + pack-test:held::tasks::Tasks::finish", uncovered = "a return from `main` that skips the wait", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a task still sleeping when `main` returned never reached its next line, and nothing was reported."
+++

When the runtime is dropped, every task is dropped at its next `.await`. The buffer is not flushed and
the message is not acknowledged. The process still exits with 0.

```rust
let stop = CancellationToken::new();
let work = TaskTracker::new();
work.spawn(consume_until(queue, stop.child_token()));

stop_requested().await;              // SIGTERM or Ctrl-C
stop.cancel();
work.close();
if tokio::time::timeout(GRACE, work.wait()).await.is_err() {
    tracing::error!(left = work.len(), "stopped before all work had finished");
}
```

* **Three steps, in this order**: stop accepting, tell everyone, wait. The wait has a limit shorter
  than the one of whoever sends the kill (10 seconds for Docker, 30 for Kubernetes, 90 for systemd,
  unless set).
* **Each loop has a branch for `stop.cancelled()`** where it is safe to stop: between two messages
  and not within one.
* **Listen for SIGTERM on Unix** as well as Ctrl-C. A service manager sends the first.
* **Give each task a child token**, as above, so that a part can be stopped alone, and stopping the whole stops
  the parts.
* **Make the wait visible.** Log what was still running at the limit.
* **Still survive `kill -9`.** A graceful stop saves time. It is not what makes data safe.

An HTTP server's half of this is `[R:a-server-finishes-what-it-accepted]`.

Failure-mode check: **if SIGTERM arrives while this line runs, what is lost?**
