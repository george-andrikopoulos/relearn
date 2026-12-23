+++
tag = "R:a-status-says-who-must-act"
title = "The status code tells the client whether to fix the request, to try again, or to give up"
error_class = "Answering 200 with an error inside, or 500 for everything that goes wrong, so that clients, retries, caches and alerts, which read only the status, all do the wrong thing"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0004 + lint:ok-with-an-error-inside-js + pack-test:blackbox:a-status-says-who-must-act", uncovered = "whether a new error is mapped to the right status", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. Codified from RFC 9110, HTTP Semantics, section 15."
+++

Software reads the number. A retry library repeats a 503 and not a 400, a cache may keep a 200, and an
alert counts the 500s. The text in the body reaches none of them.

| Status | It tells the client |
|---|---|
| 400, 422 | the request is wrong: change it, and do not repeat it |
| 401 / 403 | say who you are / you may not |
| 404 | not here, also for what this user may not know of |
| 409, 412 | it conflicts with the current state: read again, then decide |
| 429, 503 | not now: come back after `Retry-After` |
| 500 | our fault, and someone should look |
| 502, 504 | a service behind us failed, or did not answer in time |

* **Decide it in one place**: one error enum for the API, and one exhaustive `match` from its variants
  to a status, with no `_` arm. A new failure then cannot compile until someone has chosen.
* **Give each error a stable code** in the body, such as `"code": "out_of_stock"`, for the cases that
  share a status. Clients must not compare messages.
* **A 500 means a bug or an outage.** If a client can cause one with a bad request, it is a missing
  4xx, and it hides the real ones.
* **201 with `Location`** for something made, **202** for something only accepted, **204** for nothing
  to say.
* **Send `Retry-After` with 429 and 503**, or each client invents a delay.

Failure-mode check, for each error a handler can return: **reading only the number, would a client do
the right thing next?**
