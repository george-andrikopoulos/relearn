+++
tag = "R:a-wrapped-writer-keeps-its-abilities"
title = "Give a wrapped ResponseWriter an Unwrap method"
error_class = "Wrapping http.ResponseWriter to log or count, so that the wrapper hides Flush, Hijack and the deadlines of the writer inside, and streaming or a WebSocket stops working behind that middleware"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits traefik 98720726; tailscale 523b626a; gin c1d06e3, d75fcd4; mattermost 07d63e7f8; grafana bd45efac76 -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Recorder + lint:relearnvet/writerunwrap + pack-test:heldtest.KeepsFlush", uncovered = "a wrapper that holds bytes back, and a library that asserts http.Flusher itself", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it. In traefik flush, hijack and the deadlines were all broken behind a wrapper."
+++

An embedded interface passes on only its own methods. `http.ResponseWriter` has three, and `Flush` and
`Hijack` are not among them.

```go
type recorder struct {
    http.ResponseWriter
    code int
}
func (r *recorder) WriteHeader(code int) { r.code = code; r.ResponseWriter.WriteHeader(code) }
func (r *recorder) Unwrap() http.ResponseWriter { return r.ResponseWriter }   // this line

err := http.NewResponseController(w).Flush()   // not: w.(http.Flusher)
```

On Go 1.27.5 the server's own writer was an `http.Flusher`, and the wrapper was not. The controller returned
`feature not supported` without `Unwrap`, and worked with it.

* **Write `Unwrap` in every wrapper that passes bytes straight on.** `http.ResponseController` follows it to
  the writer that can do the work.
* **A wrapper that holds bytes back needs its own `FlushError`**, which empties its buffer and then flushes the
  inner writer. With only `Unwrap` around a gzip writer, `Flush` returned no error, and the client got the
  gzip header without the line.
* **Call the controller in the handler, and check its error.** A type assertion does not look through
  `Unwrap`: it gave `false` for both wrappers.
* **Add a real `Flush` only where an older library asserts for it.** Do not claim a method that the inner
  writer does not have: a caller that sees it will use it.
* **Start `code` at 200.** A handler that only writes never calls `WriteHeader` on the wrapper, and the log
  then shows 0.
* **Test the whole chain**: send one flushed line through the real middleware, and read it before the handler
  ends.

Failure-mode check, for each wrapper: **what could the inner value do that this one cannot?**
