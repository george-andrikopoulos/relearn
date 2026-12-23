+++
tag = "R:every-request-has-a-limit"
title = "Every request is limited in size, time and number before any work is done for it"
error_class = "Serving requests with the framework's defaults and assuming that they limit something, so that one slow, large or repeated request uses the memory, connections or time of all the others"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + lint:server-without-limits-go + pack-test:blackbox:every-request-has-a-limit", uncovered = "a limit for each client, and work that one small request makes large", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a handler that slept was still running when the client gave up after 1.5 seconds, and a body of just over 2 MiB was refused as `Bytes` but accepted when the handler read the `Request` itself."
+++

```rust
let app = routes
    .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, REQUEST_LIMIT));
```

* **Size.** Axum's 2 MiB default holds for extractors such as `Json` and `Bytes`. A handler that takes
  the raw `Request` or streams the body has none, and `tower_http`'s `RequestBodyLimitLayer` covers
  both. Set it near what the route needs.
* **Inner sizes as well.** A small body can ask for much: a list of 100,000 IDs, a page size of a
  million, a deeply nested document. Put the maximum in the type. A compressed body needs a second limit,
  after it is unpacked (`[R:a-size-limit-counts-the-unpacked-bytes]`).
* **Time.** Axum sets none. A `TimeoutLayer` drops the handler, so read
  `[R:a-handler-stops-when-its-client-leaves]` first.
* **Number.** Limit requests in progress, and refuse beyond that with 503. A fast refusal keeps the
  service alive, and a growing queue does not.
* **Per client.** Limit the expensive and the guessable -- login, search, export -- by account and by
  address, with 429 and `Retry-After`.
* **Header and idle time** are the reverse proxy's part, if there is one. Know whether it sets them.

Failure-mode check, for each route: **what is the most that one request may cost, and which line says
so?**
