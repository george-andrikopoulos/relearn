+++
tag = "R:a-context-is-passed-and-honoured"
title = "A context is the first parameter of every call that can block, is never stored, and is honoured"
error_class = "Calling `context.Background()` or `context.TODO()` deep in a call chain, storing a context in a struct, dropping the cancel function, or accepting a context and never checking it -- so a cancelled request keeps querying the database, a timeout set at the edge never reaches the call that hangs, and a shutdown waits on work nobody wants"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits argo-cd 773bd3ecb; tailscale f29f127a; thanos 9b5f1fe5; containerd 0bc9f7b54, b550526cc; minio b1c849be -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:contextcheck + lint:relearnvet/ctxblock + pack-test:heldtest.Stops", uncovered = "whether a socket read, a long computation or work shared by several callers ends with the right context", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Cancellation in Go is cooperative and travels only by being passed; one function in a chain that mints a fresh background context silently cuts every deadline above it off from every call below it, and nothing fails -- the work simply never stops."
+++

A `context.Context` carries a deadline and a cancellation signal down a call chain. It works
only if every function on the way passes it on and every blocking call watches it.

```go
func (s *Store) Load(ctx context.Context, id UserID) (User, error) {
    ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
    defer cancel()
    row := s.db.QueryRowContext(ctx, q, id)   // the Context variant, not QueryRow
    ...
}
```

* **First parameter, named `ctx`**, on every function that does I/O, waits, or calls something
  that does. Use the `...Context` variants: `QueryContext`, `http.NewRequestWithContext`,
  `exec.CommandContext`.
* **Never mint a root below `main`.** `context.Background()` belongs in `main`, tests and
  top-level jobs; `context.TODO()` marks a gap to close. Work that must outlive its request uses
  `context.WithoutCancel(ctx)` (1.21+), which keeps the values and drops the cancellation.
* **Clean up with a context of its own, and give it a deadline.** After a cancellation, a cleanup
  call that takes the same `ctx` fails at once and releases nothing. `WithoutCancel` drops the
  deadline too, so use both:
  `context.WithTimeout(context.WithoutCancel(ctx), cleanupLimit)`. containerd's garbage collector
  had the first half only. One call that never returned held its lock for four and a half hours
  (a9d5caf7f).
* **Work that others will use does not take one caller's context.** That is a shared fetch, a cache fill, an
  unlock, or a connection that lives on after the handler. When the first caller leaves, all the others
  get `context canceled`. Argo CD cancelled a git fetch that several requests waited for, and minio could not
  release a lock. Give such work `WithoutCancel` and a limit of its own.
* **Never store a context in a struct** — the `context` package documentation says so — because
  a stored context outlives the call it described.
* **Always call the cancel function**, usually by `defer cancel()`; `go vet`'s `lostcancel`
  reports a dropped one, which otherwise leaks the timer until the parent ends.
* **Honour it in your own loops**: `select { case <-ctx.Done(): return ctx.Err(); case ... }`,
  and check `ctx.Err()` between steps of long CPU-bound work.
* **Values are for request-scoped data** — a trace ID — never for optional parameters, which
  belong in the signature.

`contextcheck` and `noctx` in golangci-lint report a chain broken by a fresh context and an HTTP
request built without one.

Failure-mode check: **if the caller cancels now, which line in this call chain notices, and how
soon?**
