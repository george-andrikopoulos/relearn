+++
tag = "R:the-go-directive-decides-loop-semantics"
title = "The `go` line in go.mod decides language semantics, including whether a loop variable is per iteration"
error_class = "Assuming the Go 1.22 loop-variable semantics -- a fresh variable per iteration -- in a module whose go.mod declares an older `go` version, or lowering that directive, or copying code between modules -- so every closure and goroutine started in a loop sees the last value, the bug the language change was meant to remove returns, and the same source behaves differently in two repositories"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearnvet/loopversion", uncovered = "a package that does not build on the checking system, and a nested module where nobody runs the check", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Go changed what a loop variable means in 1.22, and gated the change on each module's `go` directive rather than on the compiler version, so whether a closure in a loop captures the right value depends on a line most readers never open."
+++

Since Go 1.22 each iteration of a `for` loop has its own variable, so a closure or goroutine
started in the loop captures that iteration's value. The new meaning applies only to packages
in a module whose `go.mod` says `go 1.22` or later. Below that, one variable is shared by every
iteration:

```go
for _, job := range jobs {
    go func() { run(job) }()   // go 1.22+: each job. go 1.21 or lower: usually the last job, many times
}
```

* **Keep the `go` directive at or above 1.22**, and treat lowering it as a change in language
  semantics, not a compatibility tweak.
* **Look for `//go:build go1.x` lines too.** One that names a version below 1.22, such as `go1.15`, compiles
  that file with the loops of Go 1.21, also in a module that says `go 1.27`. syncthing has one in
  `lib/connections/quic_dial.go`, in a module at 1.26.2.
* **Code copied between modules carries the reader's assumption, not the semantics.** Before
  moving loop code into a module with an older directive, check the directive.
* **Know what the directive also sets**: since 1.21 it is a minimum toolchain requirement, and
  the `toolchain` line may select a newer compiler; neither changes which semantics apply.
* **Pass the value explicitly where clarity matters** — `go run(job)` or a parameter — so the
  meaning does not depend on the module at all.

`go vet`'s `loopclosure` reports a capture in modules below 1.22 only when the `go` or `defer` statement is the
last one in the loop. With a line after it, and for a closure kept in a slice, it said nothing.

`[R:a-closure-binds-the-name-not-the-value]` is the same hazard in Python, which has no
directive to fix it.

Failure-mode check, for every closure created in a loop: **which `go` version does this
module's go.mod declare?**
