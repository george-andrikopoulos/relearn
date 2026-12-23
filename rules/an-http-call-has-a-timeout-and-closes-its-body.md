+++
tag = "R:an-http-call-has-a-timeout-and-closes-its-body"
title = "An HTTP client has a timeout, a response body is always closed, and the status code is checked"
error_class = "Using `http.Get` or `http.DefaultClient`, which have no timeout, so one slow server holds a goroutine and a connection forever; not closing or not draining `resp.Body`, so connections are never reused and descriptors leak; treating any response without a transport error as success, so a 500 page is parsed as data; or serving with `http.ListenAndServe` and no server timeouts"
home = { kind = "domain", name = "go-service" }
created = "2026-12-12"
origin = "codified"
source = "Commits go 1179cfc9b4 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:held.Client + lint:forbidigo + lint:relearnvet/httplimits", uncovered = "a client inside an SDK, a server without a write timeout, and whether the limits fit the slowest caller", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. The standard library's convenience functions are the shortest way to make a request or start a server, and both default to waiting forever; the omission shows only when a peer is slow, at which point every goroutine waiting on it piles up."
+++

```go
var client = &http.Client{Timeout: 10 * time.Second}   // one client, reused

req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
if err != nil { return err }
resp, err := client.Do(req)
if err != nil { return fmt.Errorf("get %s: %w", url, err) }
defer resp.Body.Close()
if resp.StatusCode != http.StatusOK {
    return fmt.Errorf("get %s: status %d", url, resp.StatusCode)
}
```

* **No default client.** `http.Get`, `http.Post` and `http.DefaultClient` have no timeout.
  Build one `http.Client` with `Timeout`, reuse it (it pools connections), and pass a context
  for per-call deadlines (`[R:a-context-is-passed-and-honoured]`).
* **Close every body**, on every path where `err == nil` — including error statuses.
  A connection is used again only when its body was read to the end. On Go 1.27 `Close` reads a rest of
  up to 256 KB by itself (1179cfc9b4). Read it yourself (`io.Copy(io.Discard, resp.Body)`) where the rest
  can be larger, or where the program is built with an older Go.
  `bodyclose` in golangci-lint reports a body never closed.
* **A status code is not an error.** `client.Do` returns `err == nil` for a 404 or a 503; check
  the status before decoding, and bound what you read (`io.LimitReader`).
* **A server sets its timeouts**: an `http.Server` with `ReadHeaderTimeout` at least, plus
  `ReadTimeout`, `WriteTimeout` and `IdleTimeout` as the handlers allow, and
  `http.MaxBytesReader` on request bodies. `gosec`'s `G112`/`G114` report the bare
  `ListenAndServe`.

Failure-mode check, for every request: **if the peer never answers, how long does this wait, and
does the connection come back to the pool?**
