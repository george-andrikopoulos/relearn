+++
tag = "R:only-your-own-code-runs-under-a-lock"
title = "Under a lock, run only code that you can see to its end"
error_class = "Calling a callback, waiting on a queue or the network, dropping someone else's value, or taking a second lock while holding the first, so that the program stops when that code needs the same lock"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits h2 ab6f148; celery 30838641, 30402bd0; minio 22aa16ab, 3415c4dd; consul 1b3b4fc65; kafka 1808171138; spring-framework 66cce0bb3b, 50a26dbe97 -- in Rust, Python, Go and Java -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::EventLock + lint:clippy::disallowed_types[std::sync::Mutex]", uncovered = "whether a blocking send, or the drop of a foreign value, runs inside the closure", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects in four languages, and tokio and Prometheus from the first reading, had fixed a deadlock of this kind. Most needed a full queue or a rare order of events, so tests had passed."
+++

A lock is safe to hold while you can name every line that runs until it is released. A call that leaves
your code can come back for the same lock, or wait for someone who needs it.

```text
wrong:  lock; for each listener: listener(event); unlock
right:  lock; to_call = copy of listeners; unlock; for each: listener(event)
```

* **Take what you need, unlock, then call.** This holds for listeners, factories, loaders, and
  "compute if absent" functions of a concurrent map.
* **Do not send or receive under a lock.** A queue is only free until it is full. In minio the sender
  held the lock that the closing side needed.
* **A destructor or finaliser is a call.** Dropping a user's value ran code that wanted h2's lock.
  Python's garbage collector can run `__del__` at any allocation, also inside your own locked section.
* **Give locks one order, and write it down.** Kafka's repair was one sentence: the store lock first,
  then the position lock. Two orders in two places deadlock only when both run together.
* **After you lock again, check again**: `[R:a-check-before-the-lock-is-made-again-inside]`.
* **Test it** with a callback that calls back, and with a queue of size one.

Failure-mode check, for each call between lock and unlock: **can I open its source and see that it takes
no lock and waits for nothing?**

Local forms: `[R:shared-state-is-locked-or-owned]` (Go), `[R:a-lock-is-hidden-behind-sync-methods]`
(tokio), `[R:never-block-on-a-rust-lock-while-attached]` (pyo3).
