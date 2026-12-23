+++
tag = "R:a-server-finishes-what-it-accepted"
title = "A server that is told to stop stops accepting, finishes what it has, and gives up after a limit"
error_class = "Running a server with no graceful shutdown, so that each deployment cuts off the requests in progress, or with one that has no limit, so that a single open stream keeps the old process alive until it is killed"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + pack-test:blackbox:a-server-finishes-what-it-accepted", uncovered = "the readiness check, and the time that the platform gives before it kills", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a graceful shutdown let a 200 ms request finish with 200, and with one hanging request the server had still not ended after a second."
+++

```rust
let serve = axum::serve(listener, app).with_graceful_shutdown(stop.child_token().cancelled_owned());
tokio::select! {
    ended = serve.into_future() => ended?,
    () = async { stop.cancelled().await; tokio::time::sleep(GRACE).await } => {
        tracing::error!("requests were still open at the limit");
    }
}
```

* **`with_graceful_shutdown` waits without a limit.** Event streams, WebSockets and long polls do not
  end on their own. Give them the same stop signal, and put a limit around the whole.
* **Be reported unready first.** A load balancer goes on sending for a few seconds after the stop
  signal, so fail the readiness check, wait for it to notice, and then stop accepting.
* **Keep live and ready apart.** *Live* fails only when a restart would help. *Ready* says that it can
  serve now. A liveness check that asks the database restarts every instance when the database is
  slow.
* **Then finish the background work** that the requests left behind
  (`[R:shutdown-waits-for-what-was-started]`), and close the database last.
* **Start in the opposite order**: configuration, database and migrations first, and the port last. An
  open port means ready to whoever looks.

Failure-mode check: **during a deployment under load, what does a request see that arrived one
millisecond before the signal?**
