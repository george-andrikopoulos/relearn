+++
tag = "R:an-interrupt-is-passed-on"
title = "When you catch an interrupt, throw it on or set the flag again"
error_class = "Catching InterruptedException, often through catch (Exception e), and carrying on, so that the thread forgets it was asked to stop, or a permit or a lock taken on the way is never given back"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits netty 7ba7da0f0; caffeine 9aee1dfb, c6bbcd0d; guava 8f0350a21; spring-framework 7565c51dc5, 66125a569e; kafka f51696cdbe, 1fd9dd5805; redisson 2644b2b57, c1b02f29e, f96b1e409; agrona 853c1dbd; elasticsearch b93625360f7, 4e553c2eae7; tomcat 208f0e537a, d9cb0b0635 -- read 2026-12-23"
status = { kind = "partial", by = "lint:InterruptForgotten + lint:InterruptedExceptionSwallowed", uncovered = "an interrupt inside another exception or under catch (Throwable), and the permits and locks the interrupted path holds", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Eight Java projects had fixed it. In redisson an interrupted tryLock left a watchdog that renewed the lock for ever. The Java claims were then run on JDK 25; what it says about other projects comes from their commits."
+++

Throwing `InterruptedException` clears the thread's flag. If you catch it and go on, nobody above you can
see that the thread was asked to stop.

```java
try {
    item = queue.take();
} catch (InterruptedException e) {
    Thread.currentThread().interrupt();   // the flag is back for the caller
    return Optional.empty();              // and this method stops
}
```

* **Declare `throws InterruptedException`** if you can. Restore the flag where the signature does not allow
  that.
* **`catch (Exception e)` and `catch (Throwable t)` catch it too.** Guava, Caffeine and Spring had missed
  it there. Test for it before you log.
* **Do not go round a loop again with the flag set.** The next blocking call throws at once: 28,000 turns in
  100 ms. Tomcat's pool never closed that way. Leave the loop, or remember the interrupt and restore the flag
  after it.
* **`LockSupport.park()` returns on an interrupt without an exception**, and at once every time after that,
  because the flag stays set. Check the condition and the flag.
* **Never interrupt a thread that reads a shared `FileChannel`.** The interrupt closes the channel for every
  reader. Elasticsearch did it with `shutdownNow()`; `shutdown()` lets the read finish.
* **Undo what you took.** After an interrupted wait, ask whether the permit, the lock or the renewal timer
  may still arrive, and give it back if it does (`[R:a-permit-is-given-back-once-on-every-path]`).
* **Cleanup that blocks fails under a set flag.** Kafka's `close()` gave up after one poll, and
  `ExecutorService.close()` interrupts the tasks it was to wait for. Clear the flag, close, then restore it.
* **A callback from outside can throw it unchecked**, from Kotlin or a sneaky throw. Guard the call.
* **`cancel(true)` on a `CompletableFuture` interrupts nobody.** The task runs on. The `Future` that
  `ExecutorService.submit` returns does interrupt it.
* **Test with `Thread.currentThread().interrupt()` before the call**, and assert the flag after it.

Failure-mode check: **after this catch block, how does the code above learn that it must stop?**

Error Prone's `InterruptedExceptionSwallowed` finds the wide catch and says nothing about an empty
`catch (InterruptedException e)`. Which exceptions to catch is `[R:exceptions-name-what-failed]`. The Rust
and Python cousins are `[R:a-dropped-future-stops-at-its-await]` and
`[R:a-cancelled-await-leaves-shared-state-whole]`.
