+++
tag = "R:an-error-answer-hides-the-cause"
title = "An error answer carries a code and a reference, and the cause goes to the log"
error_class = "Returning the text of an internal error to the client -- a SQL message, a file path, an upstream address, a backtrace -- because it was easy to pass on, which shows an attacker the inside and gives a user nothing to do"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0308 + lint:error-text-in-answer-go + pack-test:blackbox:an-error-answer-hides-the-cause", uncovered = "a cause that passes through a variable, in a failure that no test causes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a handler that panicked sent no answer at all: the connection was closed."
+++

```json
{ "type": "https://api.example.com/errors/out-of-stock", "title": "Out of stock",
  "status": 409, "code": "out_of_stock", "reference": "01JF8Q3W" }
```

* **Write the cause to the log and give the client the reference** that finds it. Support then asks for
  eight characters and not for a screenshot.
* **Use one format for every error**, the framework's own included. RFC 9457 defines a common one,
  `application/problem+json`.
* **Make the safe way the only way.** The error type that becomes a response has a variant such as
  `Internal { reference }` with no field for a message, so there is no place for a database error's
  text to go.
* **Tell the client everything about its own mistake**: which field, and what was expected. Hiding
  that protects nobody. All wrong fields at once are better than one at a time.
* **Answer the same for "no such user" and "wrong password"**, and in about the same time
  (`[R:an-answer-does-not-say-who-has-an-account]`).
* **Catch a panic at the edge**, with `tower_http`'s `CatchPanicLayer`, so that the client gets a 500
  and not a closed connection. Then count it as a bug.

Failure-mode check, for each error response: **which words in it came from a library?**
