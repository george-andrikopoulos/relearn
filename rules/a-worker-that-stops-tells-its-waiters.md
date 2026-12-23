+++
tag = "R:a-worker-that-stops-tells-its-waiters"
title = "Every way out of a worker answers those who wait for it"
error_class = "Returning, failing or shutting down on a path that does not complete the promise, close the channel or send the reply, so that the caller waits for ever and no error is reported"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits neon 72b3c9cd, 517a3d0d; consul 0ac8ae6c3; moby f138a5bba9; h2 30998f2; celery 992e9b5d; netty 1cc6a79d4, 3e8052465; undici 9ceae23f; trpc 89c7140c -- in Rust, Go, Python, Java and JavaScript -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Reply", uncovered = "whether a worker that hangs, or a promise made without Reply, tells its waiters", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Eight projects in five languages had fixed a hang of this shape. In consul one early return stopped every new connection until the server was restarted."
+++

The normal path answers. The hang is on another path: an early return, a shutdown, a cancel, an error
inside the code that reports errors. Nothing crashes and nothing is logged.

```text
wrong:  loop { job = take(); if shutting_down { return }; job.reply(run(job)) }
right:  loop { job = take(); if shutting_down { job.reply(Stopped); break }; ... }
        for each job still in the queue: job.reply(Stopped)
```

* **List the exits, and name for each the line that answers.** Include a panic or exception, a cancel,
  a full queue, and an answer that could not be decoded.
* **Put the answer in what always runs**: `finally`, `defer`, a guard's `Drop`. Then a new early return
  cannot skip it.
* **Answer those who are still in the queue** when the worker ends, and refuse those who come later.
* **Tell every kind of waiter.** h2 woke the receiving task after a reset, and not the sending one.
* **Give the answer that is final.** Celery stored "will retry" for a task that nothing would run again,
  so callers waited.
* **Check the error path's own errors.** Netty passed an empty cause to its "failed" call. That threw,
  and the handshake never ended.
* **Give the waiter a limit as well.** It is the second line of defence, and it is what makes the
  missing answer visible.

Failure-mode check, for each `return` in this worker: **who is waiting now, and which line tells them?**

The waiter's half is `[R:every-outside-wait-has-a-deadline]` in tokio and
`[R:every-goroutine-has-a-way-to-stop]` in Go.
