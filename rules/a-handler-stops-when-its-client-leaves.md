+++
tag = "R:a-handler-stops-when-its-client-leaves"
title = "A handler is dropped at its next await when the client disconnects, so a change that must finish runs in its own task"
error_class = "Writing a handler as a sequence of steps -- charge, record, send -- as though it always reaches the end, when the server drops it at an `.await` as soon as the client closes the connection or a timeout fires"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0423 + pack-test:work_goes_on_when_its_client_leaves + pack-test:blackbox:a-handler-stops-when-its-client-leaves", uncovered = "a process that dies between two steps", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a client that closed its connection after 80 ms left a 300 ms handler stopped at step 1 of 2, with only its destructors run."
+++

```rust
async fn pay(State(app): State<App>, Json(order): Json<PayOrder>) -> Result<Json<Paid>, ApiError> {
    let paid = app.tasks.spawn(charge_and_record(app.orders, order)).await??;
    Ok(Json(paid))
}
```

A user who closes the tab, a phone that changes network and a proxy that gives up all do this. It
happens every day, and never in a test with a patient client.

* **Give what must finish its own task**, and let the handler wait for that. Dropping the handler then
  drops the wait and not the work. The task has an owner, here a `TaskTracker`, so that shutdown waits
  for it (`[R:a-spawned-task-has-an-owner]`).
* **One database transaction needs no task.** Dropped before its commit, it rolls back.
* **Two systems do.** Better still, record the intention first and let a worker carry it out, which
  survives a crash as well.
* **For a pure read, being dropped is a gain**: the work stops when nobody wants the answer.
* **A `TimeoutLayer` drops in the same way**, so a limit on requests makes this more frequent.
* **The client does not know what happened.** It will ask again (`[R:a-retried-request-acts-once]`).

It is the general rule `[R:a-dropped-future-stops-at-its-await]`, with a stranger holding the switch.

Failure-mode check, for each `.await` in a handler that changes something: **if the client leaves here,
who finishes?**
