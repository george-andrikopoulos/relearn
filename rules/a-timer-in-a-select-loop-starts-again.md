+++
tag = "R:a-timer-in-a-select-loop-starts-again"
title = "A future written inside a select loop starts again on every turn, so pin what must last outside it"
error_class = "Writing `_ = sleep(limit) =>` as a branch of a `select!` inside a loop and expecting an overall limit, when each turn makes a new timer, so that any other branch that keeps firing postpones it for ever"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-test:total-time-under-steady-traffic", uncovered = "a select loop without a test of its total time", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a 50 ms `sleep` in a loop whose other branch fired every 10 ms had not fired after 300 ms; the same `sleep` pinned outside the loop did."
+++

```rust
let limit = tokio::time::sleep(SESSION_LIMIT);
tokio::pin!(limit);
loop {
    tokio::select! {
        message = inbox.recv() => match message { Some(m) => handle(m).await?, None => break },
        () = &mut limit => return Err(SessionError::TooLong),
    }
}
```

`select!` evaluates each branch's expression every time it is reached. A timer inside therefore
measures the time since the last event, and a timer outside measures the time since the start.

* **Both are useful, so say which one it is**: `IDLE_LIMIT` inside, `SESSION_LIMIT` outside. To restart
  a pinned timer on purpose, call `limit.as_mut().reset(deadline)`.
* **The same holds for any future with progress in it.** A request started inside the loop is dropped
  and sent again on each turn. Start it once, outside.
* **A finished future must not be polled again.** Leave the loop, or guard the branch with
  `, if !done`.
* **Branches are tried in random order.** Add `biased;` where one must win, such as shutdown, and put
  it first.
* **While a handler runs, no branch is watched.** `handle(m).await` above delays the limit and
  shutdown for as long as it takes, so a slow handler goes to a task.

Failure-mode check, for each branch of a `select!` in a loop: **should this start again whenever
another branch fires?**
