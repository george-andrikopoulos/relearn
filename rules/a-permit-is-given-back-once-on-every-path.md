+++
tag = "R:a-permit-is-given-back-once-on-every-path"
title = "A permit, a lock or a pool slot is given back once, on every path out"
error_class = "Taking a permit, a lock or a pool slot and handing the release to code that may never run -- a task the executor refuses, a thread that does not start, a thenApply that a failure skips -- so that each failure costs one slot and the last one stops the service"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits spring-framework 14579b7848; resilience4j 2f3d998c; redisson c1b02f29e; netty 430fdff6b, 21dd89eb6, da4c183d9; pulsar 5be997af1b; pgjdbc b5080e76; tomcat babbe9deb1, eb0a043e66; trino 414730194e; kafka 446b071a2e, 2cf3c3ad9b; elasticsearch e4bc1f8e93e; vert.x 802eb446c; jetty.project 5b0427f9cc; logging-log4j2 6c9418ff4; caffeine 21e94dd1 -- read 2026-12-23"
status = { kind = "partial", by = "type:Permit + lint:RawSemaphore + lint:ReleaseMayNotRun", uncovered = "a slot that a counter, a lock, a callback or a library pool keeps", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Fourteen Java projects had fixed it. In Spring, a thread that could not be started kept its permit, and once the limit was used up every later submit waited for ever. The example and the claims were run on JDK 25."
+++

A leaked permit makes no noise. The service loses one slot for each failure, and stops at the last one.

```java
sem.acquire();
pool.execute(() -> { try { work(); } finally { sem.release(); } });   // refused: 0 of 1 left, for ever

sem.acquire();                       // outside the try: if it throws, there is nothing to give back
try {
    work();
} finally {
    sem.release();
}
```

* **Put the acquire directly before the `try`**, with nothing between them. Inside the `try`, an interrupted
  `acquire()` still runs the `finally`, and a semaphore of one then holds two. With a lock the `unlock()`
  throws `IllegalMonitorStateException`, and the caller never sees the interrupt.
* **Until the task has started, the permit is yours.** `execute` can refuse, and `Thread.start` can throw
  `OutOfMemoryError`. Catch `Throwable` there, give the permit back, and throw it on.
* **Give it back once.** If the executor runs the task in the caller, the task and your `catch` both release.
  Put the permit in an object whose `close()` works once.
* **Release in `whenComplete` or `doFinally`**, not in `thenApply` or `doAfterTerminate`. A failure skips the
  first, a cancel the second. Attach it to the source: if somebody cancels the future that `whenComplete`
  returned, the release never runs.
* **Code you were given can throw**: a predicate, a listener, a ticker. Resilience4j and Caffeine each lost
  a slot there.
* **Decide once whether you took it.** Tomcat asked the configuration at `lock()` and again at `unlock()`,
  and somebody changed it in between.
* **Test it**: refuse the task, throw from the callback, cancel the wait, and assert `availablePermits()`.

```java
public final class Permit implements AutoCloseable {
    private final Semaphore from;
    private final AtomicBoolean open = new AtomicBoolean(true);
    private Permit(Semaphore from) { this.from = from; }
    @MustBeClosed public static Permit take(Semaphore s) throws InterruptedException {
        s.acquire();
        return new Permit(s);
    }
    @Override public void close() { if (open.compareAndSet(true, false)) from.release(); }
}
```

With `try (Permit p = Permit.take(sem))` the compiler writes the release, and Error Prone's `MustBeClosed`
refuses a `take` outside a `try`.

Failure-mode check: **if the next line throws, or never runs, who gives this back?**

For streams and connections see `[R:close-what-you-open]`; for the interrupted wait,
`[R:an-interrupt-is-passed-on]`. The Go cousin is `[R:a-failed-step-releases-what-came-before]`.
