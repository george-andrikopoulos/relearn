+++
tag = "R:a-fetch-resolves-on-an-error-status"
title = "fetch resolves on a 404 or a 500 and sets no deadline: check ok, and pass a timeout"
error_class = "Treating a resolved `fetch` as success, so that an error page is parsed as data or silently ignored, and giving it no time limit, so that a server that accepts the connection and never answers leaves the caller waiting"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:no-restricted-globals + lint:no-restricted-imports + pack-test:lib/http.ts", uncovered = "retries with no limit, and another HTTP library that resolves on an error status", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, a 500 response resolved with `ok` false, a second read of the body threw a TypeError, and `AbortSignal.timeout(200)` ended a request that was never answered after 211 ms."
+++

`fetch` rejects when there is no response: no network, a refused connection, an abort. Any response at
all is a success to it, a 500 included.

```js
const res = await fetch(url, { signal: AbortSignal.timeout(5_000) });
if (!res.ok) throw new HttpError(res.status, url);
const order = parseOrder(await res.json());
```

* **Check `res.ok` before the body**, in one wrapper that the whole codebase calls, so that no caller
  can forget it. An error page parsed as JSON fails later, with a message about `<`.
* **Always pass a time limit.** To combine it with the user's own cancel, use
  `AbortSignal.any([scope.signal, AbortSignal.timeout(ms)])`. The limit covers reading the body too.
* **Tell the failures apart**: `TimeoutError`, `AbortError` when the caller gave up, and `TypeError`
  for a network fault. The second is not an error to report.
* **Retry only what is safe to repeat**: a `GET`, or a request with an idempotency key. Wait longer
  each time, add some randomness, and set a limit.
* **A body can be read once.** Read it into a variable, or `clone()` the response first.
* **Then parse it** (`[R:a-response-is-unknown-until-parsed]`). A 200 says nothing about the shape.

Failure-mode check, for each request: **what does this code do with a 500, and with a server that
never answers?**
