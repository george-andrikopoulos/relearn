+++
tag = "R:a-retried-request-acts-once"
title = "A request that changes something can be sent twice and still acts once"
error_class = "Handling a POST that charges, orders or sends as though it arrives exactly once, when a client that got no answer has to send it again and cannot know whether the first one worked"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0061 + pack-test:blackbox:a-retried-request-acts-once", uncovered = "a key that is stored outside the transaction of the effect, and the call to a partner", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. Codified from RFC 9110, section 9.2.2, on idempotent methods and automatic retries."
+++

A lost answer and a lost request look the same to the client. Whoever retries for safety then acts
twice, and whoever does not retry may not have acted at all. Only the server can settle it.

* **Let the client name the attempt**: an `Idempotency-Key` header, one random value per intention and
  the same on every retry. Require it for whatever costs money or leaves the system.
* **Store the key with the effect, in one transaction**, under a unique constraint. A key checked
  first and stored later lets two parallel retries through (`[R:a-read-then-write-is-one-transaction]`).
* **Answer the repeat with the first answer**, status included, and not with an error.
* **Same key, other body: refuse** with 422. It is a bug in the client. Keep a hash of the body to see
  it.
* **Scope the key to the user**, and state how long it is kept.
* **Prefer an operation that repeats naturally**: `PUT /orders/{id}` with an ID made by the client,
  "set to 5" and not "add 1". Then no key is needed.
* **Pass the key on.** If the handler calls a payment service, that call can be repeated too.
* **PUT and DELETE are promised to be idempotent**, and proxies and libraries may repeat them unasked.
  Deleting what is already gone is a success, or a 404 that changes nothing.

Failure-mode check, for each request that changes something: **the answer was lost and the client sent
it again: how many are there now?**
