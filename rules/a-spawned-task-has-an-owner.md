+++
tag = "R:a-spawned-task-has-an-owner"
title = "Every spawned task has an owner that waits for it, and its result is read"
error_class = "Calling `tokio::spawn` as a statement and dropping the `JoinHandle`, so that the task outlives whatever started it, nobody can stop it, and a panic or an error inside it ends the work without the program noticing"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-spawned-task-has-an-owner] + type:held::tasks::Tasks", uncovered = "what the program does when a task ends", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, a spawned task that panicked after its handle was dropped left the program running as if nothing had happened, and dropping a `JoinSet` stopped its task at once."
+++

Dropping a `JoinHandle` does not stop the task. It detaches it: the task runs on, and its panic or its
`Err` goes to nobody. A consumer loop that died this way looks exactly like one with nothing to do.

```rust
tokio::spawn(consume(queue));                  // detached: who learns that it ended?

let mut tasks = tokio::task::JoinSet::new();   // owned: dropping the set aborts what is left
tasks.spawn(consume(queue));
while let Some(ended) = tasks.join_next().await {
    ended??;                                   // a panic, then the task's own error
}
```

* **Keep tasks in a `JoinSet`**, a field of the type that started them, so that their life cannot be
  longer than their owner's. For tasks that end on their own by the thousand, a `TaskTracker` from
  `tokio-util` counts them without keeping each result.
* **Read both layers of the result.** The outer `Err` is a panic or an abort, the inner one is yours.
* **Decide what a dead task means.** For a loop that should never end, any return is a failure: stop
  the process, or restart the loop with a delay and a count.
* **Make detaching a named act.** Where nobody needs the outcome, call one function, such as
  `detach(name, future)`, that logs an error or a panic. A bare `tokio::spawn(..);` is then always a
  mistake that a search finds.

Failure-mode check, for each `spawn`: **if this task panics now, which line finds out?**
