+++
tag = "R:a-dropped-future-stops-at-its-await"
title = "A future can be dropped at any await, so whatever must finish together never spans one"
error_class = "Using a future in `select!`, `timeout` or an abortable task as though it either ran to the end or never started, so that dropping it at an `.await` loses bytes already read or a message already taken, or leaves half of a change made"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
source = "Commits neon 517a3d0d; helix 385a6b5a; jsonrpsee 5c65daf; qdrant 4fce0037f; sqlx f38c739f; moka 3cb2529 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "pack-test:held::testing::cancel_everywhere + pack-detector:ast-grep[cancel-unsafe-in-select]", uncovered = "a cancelled future that no such test covers", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a `read_exact` that lost a `select!` had consumed three bytes, and the next `read_exact` returned \"LOwor\" where the stream said \"HELLOworld\"."
+++

Cancelling in async Rust is dropping. `select!` drops the branches that lost, `timeout` drops what was
too slow, and `abort` drops the task. The code stops at the `.await` it was waiting in: nothing after
it runs, and only destructors do.

```rust
tokio::select! {
    read = stream.read_exact(&mut header) => read?,   // loses: the bytes so far are gone
    () = stop.cancelled() => return Ok(()),
};
```

* **Look up "Cancel safety"** in the documentation of each call used as a `select!` branch.
  `mpsc::Receiver::recv` and `read` are safe. `read_exact`, `read_to_end`, `write_all` and a lock's
  place in the queue are not.
* **Keep the state outside the future.** A framed reader (`tokio_util::codec`) owns its buffer, so a
  dropped `next()` loses nothing. A future that must go on is pinned outside the loop and polled as
  `&mut future`.
* **`send(value)` that is cancelled drops the value.** Take the place first with `reserve().await`,
  then send, which cannot wait.
* **Give a change that must finish its own task**, and wait on its handle. Dropping the handle does
  not stop the task, so the waiter may be cancelled and the work is not.
* **Clean up in `Drop`, not on the last line.** `Drop` cannot wait, so it hands over anything slow.
* **Record what must be undone before the `.await` that does it.** If `Drop` undoes only what a
  counter or a flag says was done, and the code sets that flag after the reply, a future dropped in
  between undoes nothing.
* **If one task works for a group, its end must not strand the group.** In neon the first caller took the whole
  batch and was then cancelled, and the others waited for an answer that nobody was making. Give the batch
  to a task of its own, or let `Drop` put the rest back.
* **Test every stopping point**: poll a fresh future once, twice, three times and so on, drop it each time,
  and check the state.
* **A database transaction rolls back when dropped, if the driver recorded that it began.** sqlx for
  PostgreSQL raised its depth after the reply to `BEGIN`. A future dropped while it waited put a
  connection with an open transaction back in the pool (f1e94ec3, fixed in 0.9.1). Calls to other
  systems do not roll back at all.

Failure-mode check, for each `.await` inside a future that can be dropped: **if this is the last line
that ever runs, what is left half done?**
