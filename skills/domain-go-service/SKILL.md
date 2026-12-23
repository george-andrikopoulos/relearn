---
name: domain-go-service
description: "Engineering discipline for working in go-service. Covers: a fatal log runs no defer; a retry limit counts retries; a second try needs a new body; a started process is waited for; a wrapped writer keeps its abilities; an address is joined by the library; an announced length is a claim; an error answer ends the handler; an http call has a timeout and closes its body; decoded json is not validated"
---

# domain: go-service rules

## Return the error to main: log.Fatal and os.Exit run no deferred call [R:a-fatal-log-runs-no-defer]

> Partly held by lint:revive/deep-exit + lint:gocritic/exitAfterDefer where the controls pack is installed; Fatal of a logger other than the standard one, and how a goroutine hands its error to the owner is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits runc 0688288; nebula 8c50fc3; headscale 095844e -- read 2026-12-23.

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

## Make one first attempt and then loop over the retries, so that the limit means what its name says [R:a-retry-limit-counts-retries]

> Partly held by pack-test:heldtest.CountsRetries where the controls pack is installed; a retry loop without such a test, and one word for attempts in setting, log and documentation is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits franz-go d0cb921; rqlite 18bf670; cpython e64395e8eb; authentik aa209efa9 -- read 2026-12-23.

```go
func try(retries int, f func() error) error {
	err := f()                       // the attempt that is always made
	for range retries {              // and then the retries
		if err == nil { return nil }
		err = f()
	}
	return err
}
```

| retries | calls with `tries++` and `tries >= retries` | calls here |
|---|---|---|
| 0 | 1 | 1 |
| 1 | **1** | 2 |
| 3 | **3** | 4 |

Run on Go 1.27.

* **Write the first attempt outside the loop.** Then no comparison is left to get wrong.
* **Choose one word and keep it.** "Attempts" includes the first and "retries" does not. Use the same word in
  the setting, the variable, the log line and the documentation.
* **Give "for ever" and "never" their own values** (`[R:no-sentinel-values]`). A limit of 0 is read both ways.
* **Do not sleep after the last attempt.**
* **Test the number of calls** for a limit of 0, 1 and 3, with a function that always fails, and for one that
  succeeds on the last try.

Failure-mode check: **with the limit set to 1, how often does the other side see the request?**

How long to wait between them is `[R:a-wait-is-capped-before-it-grows]`.

## Rebuild the request body before each retry [R:a-second-try-needs-a-new-body]

> Partly held by type:held.Call + lint:relearnvet/retrybody where the controls pack is installed; a retry inside an SDK or a helper, and a body too large to keep in memory is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rclone 9dfc34699, 4af0c1d90; cockroach 7ade4de6cb; tidb e2d3047ca; caddy a5e7c6e2, d52d0971; go b69f50faef -- read 2026-12-23.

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

## Wait for every process that you start, once, and only after you have read its output [R:a-started-process-is-waited-for]

> Partly held by lint:relearnvet/startwait where the controls pack is installed; reading the pipe before Wait, a path that never reaches Wait, and a command in an exported field is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits kopia 35a69db; rclone ee92673e1; navidrome e6d717c; zellij 19c15917; ripgrep 5af7707 -- read 2026-12-23.

A finished process stays in the table until its parent asks for the result. Killing it does not ask.

```go
cmd := exec.CommandContext(ctx, "ffmpeg", args...)
out, err := cmd.StdoutPipe()
if err != nil { return err }
if err := cmd.Start(); err != nil { return err }
stop := context.AfterFunc(ctx, func() { out.Close() })   // a grandchild may still hold the pipe
defer stop()

_, copyErr := io.Copy(w, out)             // first read to the end
if copyErr != nil { cancel() }            // the reader gave up: end the process
return errors.Join(copyErr, cmd.Wait())   // then wait, on every path
```

* **Prefer `Run` or `Output`.** They start, read and wait.
* **After `Kill`, call `Wait` as well.** On Linux the process was `Z` (zombie) until `Wait` ran.
* **Read before you wait.** `Wait` closes the pipe. With `go cmd.Wait()` right after `Start`, a reader that came
  20 ms late got `file already closed` and no bytes. In the right order it got all 60000.
* **Call it once.** The second call is an error. If two places may need the result, use `sync.OnceValue`.
* **With `StdoutPipe`, close the pipe yourself when the context ends.** `WaitDelay` does not help your own read:
  with a limit of 200 ms and a `WaitDelay` of 300 ms, `io.Copy` went on for 3 s, as long as a grandchild lived.
  With the `AfterFunc` it ended after 200 ms.
* **Set `WaitDelay` when the output goes to a buffer.** A child of the killed process can keep the pipe open.
  With a limit of 100 ms, `Run` came back after 3 s, and with `WaitDelay` of 200 ms after 0.3 s.
* **Close must reach the process also when closing the connection failed.** kopia returned early there.
* **Return what `Wait` says.** The exit status is the only sign that the output is complete.

All of this was run on Linux with Go 1.27 and `sh` in the place of `ffmpeg`. In the sketch, `cancel` belongs to
the `ctx` given to `CommandContext`.

Failure-mode check, for each `Start`: **which line waits, does every path reach it, and has the pipe been read
by then?**

Rust's `Child` is the same: dropping it neither ends the process nor waits for it.

## Give a wrapped ResponseWriter an Unwrap method [R:a-wrapped-writer-keeps-its-abilities]

> Partly held by type:held.Recorder + lint:relearnvet/writerunwrap + pack-test:heldtest.KeepsFlush where the controls pack is installed; a wrapper that holds bytes back, and a library that asserts http.Flusher itself is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits traefik 98720726; tailscale 523b626a; gin c1d06e3, d75fcd4; mattermost 07d63e7f8; grafana bd45efac76 -- read 2026-12-23.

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

## Join a host and a port with net.JoinHostPort, because an IPv6 address contains colons [R:an-address-is-joined-by-the-library]

> Partly held by lint:relearnvet/hostjoin + lint:govet/hostport + lint:nosprintfhostport where the controls pack is installed; an address split at a colon by hand, and a host whose variable name does not say so is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits weaviate aeaada8e; alertmanager f0be65e5; hugo 61e3122e; zed 7cca7bc6d -- read 2026-12-23.

```go
addr := host + ":" + port                 // "2001:db8::1:80"
net.Dial("tcp", addr)                     // address 2001:db8::1:80: too many colons in address

addr = net.JoinHostPort(host, port)       // "[2001:db8::1]:80"; "example.com:80" stays as it is
```

Both were run on Go 1.27. `url.Parse` refuses the first form as well, with `invalid port`.

* **Join with `net.JoinHostPort`, split with `net.SplitHostPort`.** For an address that is already a number
  use `netip.AddrPort`, whose `String` adds the brackets.
* **Keep the host without brackets inside the program.** `JoinHostPort` does not look for them:
  `[2001:db8::1]` becomes `[[2001:db8::1]]:80`. From a URL take `u.Hostname()` and `u.Port()`, not `u.Host`.
* **Put the result in `url.URL{Host: ...}`, not after `"http://"`.** With a zone, `fe80::1%eth0`, the joined
  text did not parse: `invalid URL escape`. `URL.String` writes the `%25` that it needs.
* **Say what happens when there is no port.** `SplitHostPort("example.com")` is an error, not a host with an
  empty port.
* **Look at text built for other programs**: a flag for `ssh`, a link in a page, a config file. No type
  checks them.
* **`go vet` reports `Sprintf("%s:%d", host, port)`** when the text goes to `net.Dial` in the same function. It
  said nothing for `host + ":80"`, for the same `Sprintf` written inside a call of `net.DialTimeout`, or when
  another function made the call.
* **Put `::1` in the table of every test that has a host.**

Failure-mode check: **what does this line make of the host `::1`?**

## Read what arrives, up to a limit: a length in the input is only a claim [R:an-announced-length-is-a-claim]

> Partly held by lint:relearnvet/claimedlen + type:held.ReadAnnounced + pack-property:heldtest.Bounded where the controls pack is installed; a length that is parsed by hand or comes through a parameter, in a decoder without a fuzz target is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits go-redis ea914d1; pebble 0ce8e60f; pgx 83ffb3c; rclone efc8adb0e; go a5a336cda2 -- read 2026-12-23.

```go
buf := make([]byte, announced)          // wrong: two bytes reserve 60 MB, and a huge value panics
_, err := io.ReadFull(r, buf)

if announced > maxBody {                // right: refuse first
	return nil, errTooLong
}
var buf bytes.Buffer                    // then grow with what really arrives
if _, err := io.CopyN(&buf, r, int64(announced)); err != nil {
	return nil, fmt.Errorf("read body: %w", err)
}
```

* **Compare with a limit of your own before anything else**, in the unsigned type it came in.
* **Grow with the data.** A single `make` is fine for a small length, up to a megabyte for example.
* **A count is worse than a length.** One element in the input can be a hundred bytes in memory. Limit
  the count by the bytes that are left.
* **Never call `io.ReadAll` on something from outside without a limit.** For a request use
  `http.MaxBytesReader`, which reports the excess.
* **`io.LimitReader` cuts without an error.** Read one byte more than the limit, and refuse if you get it.
* **Limit what is unpacked, not what is packed**, and limit depth and the number of entries.
* **The other side is anyone**: a server you call, a file on the disk, a peer in the cluster.
* **Fuzz it.** `go test -fuzz` finds a panic in a decoder quickly.

Failure-mode check: **what is the most memory that ten bytes from outside can make this function use?**

The arithmetic is `[R:an-integer-conversion-wraps-silently]`. The Rust form is
`[R:bytes-from-outside-never-reach-a-panic]`.

## Return right after you write an error answer [R:an-error-answer-ends-the-handler]

> Partly held by type:held.Handler + lint:relearnvet/answerreturn + pack-test:heldtest.Refuses where the controls pack is installed; an answer method that gets neither the writer nor an error is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits VictoriaMetrics fe022ed79; vault 512398206, 6c9d585fe; prometheus c20c88e0d, 68d0d3eee; caddy c35ba558; syncthing 4dfb9d7c; gitea b6f15c794; mattermost d2a9819b2, 9d06c9de9; go e64f7ef03f -- read 2026-12-23.

`http.Error` writes the answer. It does not leave the handler.

```go
func remove(w http.ResponseWriter, r *http.Request) {
    id := r.URL.Query().Get("id")
    if id == "" {
        http.Error(w, "id is required", http.StatusBadRequest)   // no return
    }
    deleteUser(id)
    json.NewEncoder(w).Encode(map[string]string{"status": "deleted"})
}
```

On Go 1.27.5 the client got status 400, and the body held both `id is required` and
`{"status":"deleted"}`. The delete had run. The compiler and `go vet` said nothing.

* **Let handlers return an error, and write it in one place.** Nobody can then write an error and go on:

```go
type Handler func(w http.ResponseWriter, r *http.Request) error

func (h Handler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
    if err := h(w, r); err != nil { writeError(w, err) }   // the only http.Error in the program
}
```

* **After the first byte of the body it is too late for a status.** The error text went out behind half a
  JSON document, with status 200. Build the body first, or end the connection with
  `panic(http.ErrAbortHandler)`.
* **Turn on `errcheck`**, which golangci-lint does by default. If such a handler calls `badRequest("id")`
  and forgets the `return`, the lost error is reported.
* **Forbid `http.Error` elsewhere** with `forbidigo`, once the program has that one place.
* **The same holds for a helper that sets a field**, such as mattermost's `c.Err`. Setting it stops nothing.
* **Test the refusal by its effect**: assert that the work did not happen, not only that the status is 400.

Failure-mode check, for each line that writes an error: **what is the next line that runs?**

An error that is lost, not answered twice, is `[R:every-error-is-checked-and-wrapped]`.

## An HTTP client has a timeout, a response body is always closed, and the status code is checked [R:an-http-call-has-a-timeout-and-closes-its-body]

> Partly held by type:held.Client + lint:forbidigo + lint:relearnvet/httplimits where the controls pack is installed; a client inside an SDK, a server without a write timeout, and whether the limits fit the slowest caller is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits go 1179cfc9b4 -- read 2026-12-23, for what was added that day.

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

## A struct `encoding/json` filled in is not a validated value: missing fields are zero, and unknown ones are ignored [R:decoded-json-is-not-validated]

> Partly held by type:held.Decode + lint:forbidigo where the controls pack is installed; whether Check names every range and every relation between fields is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gvisor ed38782b2; VictoriaMetrics baa1c24b3; gitea a25081f38 -- read 2026-12-23, for what was added that day.

`encoding/json` fills in whatever it recognises and leaves everything else alone. A nil error
means the JSON parsed; it does not mean the value is complete or correct.

```go
dec := json.NewDecoder(io.LimitReader(r.Body, 1<<20))
dec.DisallowUnknownFields()          // a misspelt key is an error, not silence
var in createUserRequest
if err := dec.Decode(&in); err != nil { return badRequest(err) }
req, err := in.parse()               // required fields, ranges, domain types
```

* **Absent is zero.** A missing `"age"` leaves `Age == 0`, indistinguishable from a real zero.
  Where absence matters, decode into a pointer or a wrapper type and check it, then convert to
  the domain type (`[R:parse-dont-validate]`).
* **Unknown fields are ignored** unless `DisallowUnknownFields` is set — a typo in a config key
  is silently the default.
* **Keys match case-insensitively**: `{"ADMIN": true}` fills a field tagged `admin`, which
  matters when one component decodes and another inspects the raw bytes.
* **Numbers into `any` become `float64`**, which loses integers above 2^53
  (`[R:a-number-is-not-an-integer]`); use `dec.UseNumber()`, or decode into typed fields.
  Money never passes through a float (`[R:money-is-not-a-float]`).
* **`omitempty` leaves out a real zero.** `0`, `false` and `""` vanish from the output, and the reader cannot
  tell them from "not set". Use it only where zero means nothing, or on a pointer. `json:"omitempty"`
  without the comma gives the field the name `omitempty`, and `go vet` does not object.
* **`Decode` reads one value and stops.** `{"a":1}{"a":2}` is no error. Call `dec.Token()` after it and expect
  `io.EOF`. Of two equal keys the last one wins, also with no error.
* **Bound the input** with `io.LimitReader` or `http.MaxBytesReader`.
* **Wire structs and domain types are separate**: the struct mirrors the JSON; a `parse` method
  turns it into types that cannot hold the invalid states
  (`[R:a-response-is-unknown-until-parsed]` is the TypeScript form).

Failure-mode check, for every decoded input: **what does this code do with a request that omits
a required field, or spells it wrong?**

<!-- relearn:generated v0.8.0 sha256=5100f868c21e37736d16d0e6d10783f4f4a9d09119cccd5443bf99de0b6e6db8 rules=R:a-fatal-log-runs-no-defer,R:a-retry-limit-counts-retries,R:a-second-try-needs-a-new-body,R:a-started-process-is-waited-for,R:a-wrapped-writer-keeps-its-abilities,R:an-address-is-joined-by-the-library,R:an-announced-length-is-a-claim,R:an-error-answer-ends-the-handler,R:an-http-call-has-a-timeout-and-closes-its-body,R:decoded-json-is-not-validated -- DO NOT EDIT; regenerate with `relearn build` -->
