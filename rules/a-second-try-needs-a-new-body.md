+++
tag = "R:a-second-try-needs-a-new-body"
title = "Rebuild the request body before each retry"
error_class = "Sending one http.Request or one io.Reader again after a failed attempt, so that the first attempt has already read it and the second sends an empty body or fails with a length error"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits rclone 9dfc34699, 4af0c1d90; cockroach 7ade4de6cb; tidb e2d3047ca; caddy a5e7c6e2, d52d0971; go b69f50faef -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Call + lint:relearnvet/retrybody", uncovered = "a retry inside an SDK or a helper, and a body too large to keep in memory", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it. In cockroach the retries of a webhook failed with a length error of their own, which hid the first one."
+++

A body is a reader, and a reader is used up. The first attempt reads it to the end.

```go
body := strings.NewReader("order 8")
for range 2 {
    req, _ := http.NewRequest("POST", url, body)
    client.Do(req)                               // the server received "order 8", then ""
}
```

Both calls returned no error on Go 1.27.5. When the same `*http.Request` was sent again on a new connection,
it failed with `http: ContentLength=7 with Body length 0`. On a kept connection it worked, because the
transport called `GetBody` itself. So a test against a local server may not find this.

* **Build the request inside the loop**, from bytes or from a function that opens the source again.
* **Or ask for a new body before each try**: `req.Body, err = req.GetBody()`. `http.NewRequest` sets `GetBody`
  only for `*bytes.Reader`, `*bytes.Buffer` and `*strings.Reader`. For another reader it is nil: set it.
  It is nil too when there is no body, so test it before the call, or a GET panics.
* **In a proxy, decide before the first byte.** To retry, you must keep the body, and that needs a limit. If
  it is too large to keep, do not retry.
* **Close the answer of the failed attempt**, or its connection is lost.
* **Test it with a server that closes the connection after the first request**, and compare what it received.

Failure-mode check, for each retry: **who read this body before, and what puts it back to the start?**

Whether the request may be sent twice at all is `[R:a-retried-request-acts-once]`.
