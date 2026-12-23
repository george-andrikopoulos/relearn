+++
tag = "R:a-cross-origin-grant-names-its-origins"
title = "Allow named origins to read your answers, and never mistake CORS for access control"
error_class = "Silencing a browser's cross-origin error with `*`, or by echoing whatever `Origin` arrives together with credentials, which lets any website read a signed-in user's data"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + lint:cors-any-origin-js + pack-test:blackbox:a-cross-origin-grant-names-its-origins", uncovered = "an origin compared with a loose pattern, and a grant made by the proxy", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With tower-http 0.6, allowing any origin together with credentials panicked when the router was built."
+++

A browser already refuses to let one site read another's answers. CORS headers *remove* that
protection for the sites they name.

* **List the origins**, complete with scheme and port, in the configuration. Compare whole strings:
  `ends_with("example.com")` accepts `evilexample.com`.
* **Never echo the request's `Origin` with `Access-Control-Allow-Credentials: true`.** The standard
  forbids `*` there, and echoing is the same thing in disguise.
* **`*` is right for public data** read without cookies or tokens, and only there.
* **Send `Vary: Origin`** when the answer depends on it, or a cache gives one site's permission to
  another.
* **It stops reading and not sending.** A simple POST from another site still arrives and still acts.
  That needs the protection in `[R:a-get-changes-nothing]`.
* **It binds browsers only.** Any other program ignores it, so every request is still authenticated
  and authorised.
* **Do not allow `null`**, which sandboxed frames and local files send.
* **Serve the page and the API from one origin where possible.** Then none of this is needed.

Failure-mode check, for each allowed origin: **if that site were taken over tomorrow, what could it
read as my users?**
