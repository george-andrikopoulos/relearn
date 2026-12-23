+++
tag = "R:every-outside-wait-has-a-deadline"
title = "Every wait on something outside the process has a deadline, set where the request begins"
error_class = "Awaiting a connection, a read, a database or another service with no time limit, because the happy path returns quickly, so that one peer that stops answering holds the task, its connection and its permit for ever"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:every-outside-wait-has-a-deadline] + type:held::wait::Timed", uncovered = "limits that add up, and a client library that the ban does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a read from a peer that sent nothing was still waiting when a one-second limit ended it; the socket itself sets none."
+++

Tokio adds no deadline of its own. A peer that disappears without closing the connection leaves a read
waiting until something else ends it, and nothing else may exist.

```rust
let answer = tokio::time::timeout(LOOKUP_LIMIT, client.lookup(id))
    .await
    .map_err(|_| LookupError::TooSlow { limit: LOOKUP_LIMIT })??;
```

* **Put the limit in the client's constructor**, so that every call has one, and a caller that needs
  another says so. Check what the client's own default is: for many it is none.
* **Pass a deadline, not a duration, through nested calls.** Three calls with ten seconds each are
  thirty. Take an `Instant` where the request begins, and use `timeout_at`.
* **Make the wait for a permit, a pooled connection or a lock part of the limit.** Under load that is
  where the time goes.
* **A timeout is an answer of its own**: a variant that carries the limit
  (`[R:errors-name-what-failed]`). It does not say that the other side did nothing, so a change that
  timed out is asked about or repeated safely, never assumed to have failed.
* **Retry with a growing, random delay and a limit on attempts**, and only what is safe to repeat.
* **A timeout works only at an `.await`** (`[R:blocking-work-cannot-be-cancelled]`).

Failure-mode check, for each call that leaves the process: **if no answer ever comes, which line gives
up, and after how long?**
