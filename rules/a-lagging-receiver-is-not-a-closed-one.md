+++
tag = "R:a-lagging-receiver-is-not-a-closed-one"
title = "Choose a channel by what happens when the reader falls behind, and handle each way that a receive ends"
error_class = "Picking a channel by its shape and writing `while let Ok(m) = rx.recv().await`, so that a `broadcast` receiver that fell behind once leaves its loop for good, or treating a `watch` as though it delivered every value"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-lagging-receiver-is-not-a-closed-one] + type:held::events::Events", uncovered = "what the program does about the missed events", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a `while let Ok` loop on a `broadcast` channel of two, after five sends, read none of them and ended, while the sender was still open and the next `recv` returned a message."
+++

```rust
loop {
    match events.recv().await {
        Ok(event) => apply(event),
        Err(RecvError::Lagged(missed)) => { warn(missed); reload().await?; }
        Err(RecvError::Closed) => break,
    }
}
```

`while let Ok(..)` treats both errors as the end. The first burst that outruns the reader then stops
it, with no message, and the service goes on without it.

| Channel | A reader that is too slow means |
|---|---|
| `mpsc`, bounded | the sender waits, so the delay reaches whoever produces |
| `broadcast` | the oldest messages are lost, and the reader is told how many |
| `watch` | only the newest value is seen, and the rest never existed for this reader |
| `oneshot` | does not apply: one value, or the sender was dropped |

* **State and events are different.** "The current configuration" is a `watch`. "An order arrived" is
  an `mpsc`. An event sent through a `watch` is lost, and state sent through an `mpsc` arrives stale.
* **After `Lagged`, reload the whole state**, since the changes that would have led to it are gone.
* **Handle a failed `send`.** It means that no receiver exists any more, which is often the only sign
  that a worker died.
* **Bound it, and choose what a full channel does**
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`): wait, refuse with `try_send`, or drop
  and count.

Failure-mode check, for each `recv` loop: **which of its exits means that everything is finished, and
which means that something went wrong?**
