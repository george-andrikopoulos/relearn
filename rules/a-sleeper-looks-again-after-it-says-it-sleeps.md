+++
tag = "R:a-sleeper-looks-again-after-it-says-it-sleeps"
title = "Say that you sleep, use a full fence, then look at the queue again"
error_class = "Setting an is-sleeping flag and checking the queue with only release and acquire, or without a second check, so the producer sees no sleeper, the consumer sees no work and the item waits"
home = { kind = "domain", name = "low-latency" }
created = "2026-12-23"
origin = "codified"
source = "Commits seastar 788c46cb; glommio 68552c2; liburing 744f415; tokio 7c8b8877, diffs read; scx ef5e1c2f, message read -- read 2026-12-23"
status = { kind = "partial", by = "type:wake::Sleeper::wait + pack-property:loom, no fence", uncovered = "whether a sleep written by hand, or one with an io_uring thread, has a model, and each producer calls the wake", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Seastar, glommio, liburing and tokio had each repaired the ordering between the flag and the queue. The example ran in loom 0.7.3 and on an x86 machine."
+++

A producer skips the costly wake when nobody sleeps. That is two threads who each write one variable and read
the other's. Without a full fence each may miss the other's write, and x86 does this too.

```rust
// the consumer, before it sleeps           // the producer
asleep.store(true, Relaxed);                work.store(true, Release);
fence(SeqCst);                              fence(SeqCst);
if work.load(Acquire) { return run(); }     if asleep.load(Relaxed) { wake(); }
park();
```

```text
                                            loom 0.7.3          x86, 300000 rounds
store Release, load Acquire, no fence       finds lost wake     both missed each other in 46
the fence, but no second look at the work   finds lost wake     not run
the fence and the second look               passes              0
```

* **Put a `SeqCst` fence between the store and the load on both sides.** Release and acquire do not order a
  store before a later load.
* **Keep `Release` and `Acquire` on the work as well.** The fence settles who sees whom, not the item behind the
  flag. With `Relaxed` on both, loom reported a concurrent read and write of the item.
* **Use a wake that is remembered**: `unpark`, a semaphore, an eventfd. It can come after the second look and
  before the park. A `notify_one` without the lock is lost there, and loom found the hang.
* **Look at the work again after the flag is set.** The first look is only for speed.
* **Clear the flag when you wake, and look once more.** scx had lost work after that step.
* **For a ring with `IORING_SETUP_SQPOLL` the kernel thread is the sleeper.** Put a full fence after the tail
  store and before you read `NEED_WAKEUP`. liburing had missed it.
* **Do not just remove the fence because it is slow.** Remove the sleep: busy-poll where the deadline asks for
  it. Or let the sleeper call `membarrier`, as glommio does, and the producer needs only a compiler fence.
* **Prove it in loom with a fence, not with `SeqCst` on the accesses.** loom does not model those fully.
* **A timeout in the park hides this.** The item is only late. Count the parks that end by timeout with work
  waiting.

Failure-mode check: **if both sides run at the same moment, which fence makes one of them see the other?**

Why a green test does not settle this is `[R:verify-ordering-on-the-weakest-target]`. What the wake costs is
`[R:transient-state-is-not-a-terminal-state]`. The same lost wakeup under a lock is
`[R:a-wakeup-finds-only-those-who-sleep]`.
