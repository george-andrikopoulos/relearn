+++
tag = "R:a-long-task-blocks-every-other"
title = "A long synchronous task stops every timer, request and click, so split it or move it to a worker"
error_class = "Doing long synchronous work on the event loop -- a `*Sync` call in a request handler, parsing or sorting a large payload, a tight loop -- so that every other request, timer and input event in the process waits for it, and wrapping it in `async` in the belief that this moves it elsewhere"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:n/no-sync + lint:@typescript-eslint/require-await + pack-test:tools/loop-watch.ts", uncovered = "how long a loop, a sort or a JSON.parse holds the thread, where no test runs it with the largest input", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. With a 300 ms loop running, a 10 ms timer fired at 301 ms on Node 24."
+++

One thread runs all of a program's JavaScript. While a function runs, nothing else does: no other
request is answered, no timer fires, no click is handled. A 10 ms timer set before a 300 ms loop
fires at about 300 ms.

* **`async` does not move work off the thread.** An `async` function runs synchronously up to its
  first `await`, and a loop with no `await` in it blocks exactly as before.
* **Awaiting a settled promise is not a pause.** Its continuation runs before timers and I/O, so a
  loop of `await null` still starves them. To let the rest run, yield to a task: `setImmediate` in
  Node, `scheduler.yield()` or `setTimeout` in a browser.
* **Keep `*Sync` calls to start-up and command-line scripts**, never in a handler. `readFileSync` and
  the synchronous crypto and compression calls hold every client for as long as they take.
* **Bound what one call may process.** `JSON.parse`, a sort or a regular expression over input of any
  size is a delay that the sender chooses. Limit the size first
  (`[R:a-regex-can-take-exponential-time]`).
* **Move real computation to a worker**: `worker_threads` in Node, a `Worker` in a browser. Passing
  the data copies it, unless its buffer is transferred, so measure that the move pays.
* **Measure the delay itself**: `monitorEventLoopDelay` from `node:perf_hooks`, or the long-task
  entries of `PerformanceObserver`. Average response time hides it.

`[R:a-coroutine-never-blocks-the-loop]` is the same rule in Python.

Failure-mode check, for each loop and `*Sync` call: **with the largest input allowed, how long does
everyone else wait?**
