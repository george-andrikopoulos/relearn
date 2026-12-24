+++
tag = "R:a-wakeup-finds-only-those-who-sleep"
title = "Change the condition under the lock before you wake, because a wakeup that finds nobody asleep is lost"
error_class = "Sending a condition-variable signal or a notify without holding the lock of the state it reports, so that it falls between a waiter's test and its sleep and the waiter sleeps for ever"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits lnd a1dd51ef; dolt 56bafb93; juicefs e7b31f3; databend e76a65e5 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Gate + lint:clippy::disallowed_types[std::sync::Condvar] + pack-property:TestAWakeBetweenTheTestAndTheSleepIsNotLost", uncovered = "whether an async wait or a raw condition variable loses a wakeup", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Go projects and one Rust project had fixed it. In dolt a cancelled request slept until the garbage collector had finished. It needs an exact moment to happen, so it shows as a rare hang."
+++

```text
waiter                          waker
lock; is it done? no
                                done = true; signal      nobody is asleep: the signal is gone
wait (sleeps for ever)
```

With the waker's two steps under the lock, they cannot come between the waiter's two.

```go
stop := context.AfterFunc(ctx, func() {
	g.mu.Lock()                      // without this line and the next, the waiter slept on after the cancel
	defer g.mu.Unlock()
	g.cond.Broadcast()
})
defer stop()

g.mu.Lock()
defer g.mu.Unlock()
for !g.open {
	if err := ctx.Err(); err != nil { return err }
	g.cond.Wait()
}
```

Run on Go 1.27 with 50 ms of sleep between the test and `Wait`: without the lock it was still asleep after 2 s.

* **Everything that the waiter tests is changed under the waiter's lock**, the stop flag and the cancellation
  too.
* **Wait in a loop that tests again.** A wakeup says "look", and not "it is done".
* **`notify_one` or `notify_all`: count who may be asleep.** One signal for two kinds of waiter can wake the
  wrong one. When in doubt, wake all.
* **Know what your tool remembers.** In tokio, `notify_one` stores one permit and `notify_waiters` stores none.
  Two calls of `notify_one` before anyone waits also wake only one. With `notify_waiters`, make the `notified()`
  future first, then test the state, then await it.
* **A send with a `default` on an unbuffered channel is a signal that can be lost.** juicefs built a condition
  variable on that. Use a buffer of one, and test the state after each receive.
* **Prefer a tool that keeps the state**: a closed channel, a `watch` channel, a semaphore, a
  `CancellationToken`. One who comes late still sees it.
* **Test by putting a sleep between the test and the wait.** Then the rare hang comes every time.

Failure-mode check: **if the signal came just before the waiter went to sleep, what would wake it?**

The worker that ends without any signal is `[R:a-worker-that-stops-tells-its-waiters]`. A poll function that
does not keep its waker is `[R:a-poll-keeps-the-latest-waker]`.
