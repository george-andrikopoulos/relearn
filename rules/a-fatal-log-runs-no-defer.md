+++
tag = "R:a-fatal-log-runs-no-defer"
title = "Return the error to main: log.Fatal and os.Exit run no deferred call"
error_class = "Calling log.Fatal or os.Exit below main, so that no deferred cleanup runs and the caller cannot shut down the rest"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits runc 0688288; nebula 8c50fc3; headscale 095844e -- read 2026-12-23"
status = { kind = "partial", by = "lint:revive/deep-exit + lint:gocritic/exitAfterDefer", uncovered = "Fatal of a logger other than the standard one, and how a goroutine hands its error to the owner", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Go projects had fixed it. In headscale a port that was in use ended the whole server from a goroutine and skipped the graceful shutdown."
+++

```go
func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)                       // the only one in the program
	}
}

func run() error {
	dir, err := os.MkdirTemp("", "job")
	if err != nil { return err }
	defer os.RemoveAll(dir)              // runs on every return; after log.Fatal it does not
	...
}
```

With `log.Fatalf` in the place of `return`, the folder was still there after the program had ended (Go 1.27).
`go vet` said nothing.

* **Allow one `os.Exit`, in `main`, after everything has returned.** Give `main` no `defer` of its own.
* **Return an error from everything else**, also from code that starts a server.
* **In a goroutine, send the error to the owner**: `errgroup`, or a channel that `main` reads. The owner then
  stops the others.
* **Bind the port before you start the goroutine**, so that "address in use" is an ordinary return value.
* **In a test, `log.Fatal` ends the test program**, and the other tests do not report. Use `t.Fatal`, and only
  in the goroutine of the test.
* **A library never ends the process of its user** (`[R:a-panic-stays-inside-its-package]`).

Failure-mode check, for each `Fatal` and `Exit`: **which deferred calls are waiting at this moment, in this
goroutine and in the others?**

The Rust form is `[R:an-exit-runs-no-destructor]`.
