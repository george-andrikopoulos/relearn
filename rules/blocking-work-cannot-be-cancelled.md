+++
tag = "R:blocking-work-cannot-be-cancelled"
title = "A timeout or an abort acts only at an await, so blocking work needs its own way to stop"
error_class = "Wrapping computation or a blocking call in `timeout`, or aborting its `spawn_blocking` task, and believing that it stops, when nothing can interrupt code that does not await"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:blocking-work-cannot-be-cancelled] + type:held::blocking::Blocking::run", uncovered = "a closure that never looks at its stop signal", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a 20 ms `timeout` around 300 ms of blocking returned `Ok` after 300 ms, and an aborted `spawn_blocking` closure ran to its end."
+++

The runtime regains control only when a future returns `Pending`. Until then it cannot check a timer,
switch task or stop this one.

* **`timeout` over code with no `.await` never fires.** It even reports success, late.
* **`spawn_blocking` moves the wait and does not make it stoppable.** Once the closure has started,
  `abort` has no effect, and a `timeout` around the handle abandons the closure without ending it. It
  keeps its thread, and the runtime waits for it at shutdown unless `shutdown_timeout` is used.
* **Give the closure a way to stop**: a `CancellationToken` or an `AtomicBool` that it checks in its
  loop, and a time limit of the blocking call's own, such as a socket or a busy timeout.
* **Limit how many run.** The blocking pool allows 512 threads, which suits waiting and not
  computing. Put a `Semaphore` of about the number of cores before computation, or use a pool made
  for it, such as `rayon`, and send the result back on a `oneshot`.
* **`join!` does not make computation parallel.** Its branches share one task: two busy branches of
  50 ms took 100. Only separate tasks can run on separate threads.
* **Split a long loop** with `tokio::task::yield_now().await` every few hundred microseconds, if it
  must stay in async code.

What may block at all inside async code is `[R:async-all-the-way]`.

Failure-mode check, for each computation and `spawn_blocking`: **what makes this stop early, and how
long after it is asked to?**
