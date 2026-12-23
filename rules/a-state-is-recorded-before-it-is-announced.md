+++
tag = "R:a-state-is-recorded-before-it-is-announced"
title = "Finish the record before the step that lets anyone else act on it"
error_class = "Sending, waking, cancelling or returning something to a pool first and updating the counter or state after it, so that the other side acts at once on a state that is not there yet"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits sqlx 5d3787ef; vector 655e4a936; grpc-go e4711283; celery 0a21142a; zfs acd414732; guava ebffd0d52 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Pool", uncovered = "whether a wake, cancel or send outside the pool comes after its state is recorded", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects in five languages had fixed the same order. In sqlx the cost was a counter that went below zero, wrapped to the largest number, and kept a worker thread at full load. In a small program with a pause between the two steps, the counter went below zero when the send came first, and never when the count did."
+++

The other side can run between any two of your lines. Once it can see the item, it may use it, finish
with it and update the same state, all before your next line.

```text
wrong:  push the connection to the pool    another task takes it: count 0 - 1 wraps around
        count += 1

right:  count += 1                         for a moment the count is one too high: harmless
        push the connection to the pool
```

* **Put the announcing step last**: the send, the wake, the cancel, the push, the close, the rename.
* **Pick the order whose half-way state is harmless.** One too many makes a reader look and find
  nothing. One too few makes it wrap, or skip real work.
* **Set the final state before you cancel.** In grpc-go, whoever woke from the cancellation could
  still see a running stream.
* **Build it completely before you publish it.** Celery made a session visible before its statements were
  prepared, and ZFS a list before its first entry was in it. Use a local variable, and assign last.
* **On the way out, reverse it**: take the item back first, then lower the count.
* **Or do both steps under one lock**, so that nobody can see the middle.
* **Test it by putting a pause between the two lines.** If the pause breaks the program, the order is
  wrong.

Failure-mode check, for each send, wake or cancel: **if the other side ran to its end before my next
line, what would it find wrong?**

`[R:transient-state-is-not-a-terminal-state]` is the reader's half, for a queue without locks.
`[R:a-dropped-future-stops-at-its-await]` needs the same order for a different reason.
