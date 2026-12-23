+++
tag = "R:every-goroutine-has-a-way-to-stop"
title = "Every goroutine has an owner that waits for it and a signal that stops it"
error_class = "Starting a goroutine with `go f()` and nothing that waits for it or can stop it -- so it blocks forever on a channel nobody reads, keeps running after the request that started it has returned, accumulates one per request until memory is exhausted, or panics with nothing to recover it and takes the whole process down"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits vault 3ba802d8d; minio 472c2d82; VictoriaMetrics 2655c02d5; etcd 625333c8b -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:held.Run + lint:relearnvet/rawgo + pack-test:heldtest.Stops", uncovered = "a function that ignores its context, and a goroutine that a library starts", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Starting concurrent work costs two characters in Go and stopping it costs a design; a leaked goroutine reports nothing, holds whatever it references, and shows up only as a slow climb in memory and goroutine count."
+++

`go f()` returns nothing: no handle to wait on, no way to cancel, no error. Everything a
goroutine needs to finish cleanly has to be given to it.

```go
g, ctx := errgroup.WithContext(ctx)
for _, u := range urls {
    g.Go(func() error { return fetch(ctx, u) })   // stops when ctx is cancelled
}
if err := g.Wait(); err != nil { ... }            // waits for all; first error cancels the rest
```

* **An owner waits for it.** `errgroup.Group` when the goroutines can fail, `sync.WaitGroup`
  (`wg.Go`, 1.25+) when they cannot. The function that starts goroutines returns only after
  they have finished, unless it hands them to something that outlives it and will wait.
* **A signal stops it.** Every loop and every blocking send or receive also selects on
  `ctx.Done()` (`[R:a-context-is-passed-and-honoured]`). A goroutine blocked on a channel nobody
  will ever read is leaked for the life of the process.
* **Call `wg.Add` before the `go` statement**, or use `wg.Go`. Inside the goroutine it can run after `Wait`,
  which then returns early. After shutdown has begun, `Add` must not run at all: check a closed flag and call
  `Add` under one lock. Vault, minio, etcd and VictoriaMetrics each repaired one of the two.
* **A goroutine never waits for itself.** A worker that calls the `Stop` which waits for that worker
  never returns. NATS did this on one error path (0ec3ef3a). The worker reports the failure and
  returns, and its owner does the stopping.
* **Start it after the last step that can fail**, or stop it on that failure path
  (`[R:a-failed-step-releases-what-came-before]`).
* **Bound how many run.** One goroutine per item of unbounded input is unbounded concurrency:
  `g.SetLimit(n)` or a worker pool
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **A panic in a goroutine ends the process.** `recover` works only in the goroutine that
  panicked, so a long-lived worker that must survive bad input recovers in its own deferred
  function (`[R:a-panic-stays-inside-its-package]`).
* **Tests check for leaks**: `go.uber.org/goleak` fails a test that leaves goroutines running.

`[R:every-task-has-an-owner]` is the Python asyncio form.

Failure-mode check, for every `go` statement: **who waits for this goroutine, and what makes it
return if the caller has gone?**
