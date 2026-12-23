+++
tag = "R:defer-runs-when-the-function-returns"
title = "`defer` runs when the function returns, not the block, and a deferred Close on a written file is checked"
error_class = "Deferring a Close inside a loop, so every file or connection stays open until the whole function returns and the process runs out of descriptors; ignoring the error from a deferred Close on a file that was written, so a failed flush reports success and the data is lost; or forgetting that a deferred call's arguments are evaluated when `defer` runs, not when the call does"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:gocritic/deferInLoop + lint:errcheck + lint:relearnvet/deferarg", uncovered = "a Close error that is only logged, and an argument that is itself a call", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. `defer f.Close()` is the idiom every tutorial teaches, and it is right for reads in a function that opens one thing; inside a loop it holds every resource to the end, and on a write it discards the only error that reports whether the data reached the disk."
+++

`defer` schedules a call for when the **surrounding function** returns — not the loop body or
the block.

```go
for _, p := range paths {
    if err := process(p); err != nil { return err }   // each file closed per iteration
}

func process(p string) error {
    f, err := os.Open(p)
    if err != nil { return err }
    defer f.Close()                                    // runs when process returns
    ...
}
```

* **A resource opened in a loop is closed in the loop**: move the body into a function so its
  `defer` runs per iteration, or close explicitly before the next one.
* **A Close that can lose data is checked.** For a written file, `Close` (and `Sync` where
  durability matters) may report the failed write:

  ```go
  defer func() {
      if cerr := f.Close(); cerr != nil && err == nil { err = cerr }
  }()
  ```

  with a named `err` result. For a read-only file a deferred Close may ignore its error, on
  purpose and said so.
* **Arguments are evaluated at the `defer`**: `defer log.Println(time.Since(start))` logs
  almost zero. Defer a closure to read values at return time.
* **Pair every acquire with its release on the next line**: `mu.Lock(); defer mu.Unlock()`,
  `ctx, cancel := ...; defer cancel()`. An `Unlock` written by hand before each `return` is
  missing from the next `return` that someone adds. NATS fixed that in several functions at once
  (6172909b).
* **What the function hands on is released only on failure**:
  `[R:a-failed-step-releases-what-came-before]`.

`[R:close-what-you-open]` and `[R:a-with-block-owns-the-resource]` are the Java and Python forms.

Failure-mode check, for every `defer`: **when exactly does this run — and if it fails, who hears
about it?**
