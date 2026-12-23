+++
tag = "R:a-path-has-one-form-before-it-is-judged"
title = "Judge the path that the router will use, not the text that arrived"
error_class = "Deciding access on the raw path or on another decoding of it than the router uses, so that an encoded letter, a double slash or a capital reaches the handler without the check"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits caddy 4ec5a5c3; astro bf9e6f9c1, 492e95f87, f38dec76a; vault e1c728322; consul d9206fc7e, 17874a546; keycloak 725d8aec32, 372cbab5c3; authelia 664d65d7f; vite 813ddd615; fasthttp 634ef44; authentik a751bc2b9; envoy 0aea250f89 -- read 2026-12-23"
status = { kind = "partial", by = "lint:raw-path-decides-js + pack-test:blackbox:a-path-has-one-form-before-it-is-judged", uncovered = "a check made in the proxy, and paths that the test does not name", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Nine projects had fixed it. Both bypasses below were run, in Express 5.3.0 and Fastify 5.12.10."
+++

One path has many spellings. If the check reads one and the router another, the difference is a way in.

```js
app.use((req, res, next) => (req.path.startsWith("/admin") ? requireAdmin(req, res, next) : next()));
app.get("/admin", handler);          // Express 5: GET /ADMIN is routed here, without the check

app.get("/admin", requireAdmin, handler);   // the check belongs to the route, and cannot miss it
```

Fastify 5 is exact about capitals and decodes the path: a check on `req.url` let `/%61dmin` pass.

* **Attach the check to the route**, or to the router that holds the protected ones. Then the matched
  route decides, and no text is compared.
* **Where one check must see all requests, ask the framework for the matched route**, such as
  `request.routeOptions.url` in Fastify, and refuse a request that matched none.
* **Bring the path to one form once, and pass that form on**: decode one time, resolve `.` and `..`, join
  double slashes. Decoding again further in gives `%252e` a second chance.
* **Refuse what has no good reason**: an encoded slash, a backslash, a zero byte, a path that still
  contains `..`. Where an id may hold a slash, as in `group%2Fproject`, split the path first and decode each
  part once.
* **A proxy and the service behind it are two readers.** A rule in the proxy for `/admin` protects only
  the spellings that the proxy knows, so the service checks again.
* **Decide what `;` means.** Some servers read `/admin;x` as `/admin` with a parameter. Envoy's router could
  ignore the parameter while its access check still saw it.
* **A file path is resolved and then compared** with the root that it must stay in, after links
  (`[R:a-file-tool-checks-the-path-after-its-links]`).
* **Test each rule with the other spellings**: `/ADMIN`, `/%61dmin`, `//admin`, `/x/../admin`, `/admin/`.

Failure-mode check: **do the check and the router read the same value, or two spellings of it?**

The same for a user name is in `[R:authorization-is-per-object-and-fails-closed]`.
