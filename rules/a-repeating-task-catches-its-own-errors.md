+++
tag = "R:a-repeating-task-catches-its-own-errors"
title = "A repeating task that throws once never runs again"
error_class = "Giving scheduleAtFixedRate, scheduleWithFixedDelay or a Timer a task that can throw, so that one failure ends the refresh, the health check or the metrics push for good, and nothing is logged"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits kafka 6145974fef; micrometer 175cc7b58; jedis 6e5a3934; resilience4j bdae34ae; jetty.project c07bab8a05 -- read 2026-12-23"
status = { kind = "graduated", to = "lint:RawSchedule", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five Java projects had fixed it. In Jedis one failed failover stopped the health check, and the client stayed unavailable after the database had come back. The example and the claims were run on JDK 25."
+++

The executor keeps the exception in the `ScheduledFuture` and cancels the rest. Nobody reads that future.

```java
timer.scheduleAtFixedRate(this::push, 0, 10, SECONDS);   // throws on run 3: 3 runs, no log line

timer.scheduleAtFixedRate(() -> {
    try {
        push();
    } catch (Throwable t) {
        log.error("push failed, next try in 10 s", t);
    }
}, 0, 10, SECONDS);
```

* **Catch inside the task, around all of it.** Log the failure and return: the next run is the retry.
* **Catch `Throwable` here.** An `Error` ends the schedule as well, and `catch (Exception e)` misses it. This
  is the outer edge of a thread, the one place where so wide a catch is right.
* **Do not use `java.util.Timer`.** One task that throws ends its thread, and with it every other task. The
  next `schedule` call fails with "Timer already cancelled".
* **A listener that the task calls is part of the task.** In Jedis the listener threw, not the check.
* **Report the last success, not only the errors.** A number that stops moving is what a dead task looks like.
* **`submit()` hides an exception in the same way.** Use `execute()` if you will not read the future. Error
  Prone's `FutureReturnValueIgnored` finds both.
* **Test it**: throw on the second run, and assert a third.

Failure-mode check: **after this task fails once, what makes it run again?**

For a worker that others wait for see `[R:a-worker-that-stops-tells-its-waiters]`; for the narrow catch
everywhere else, `[R:exceptions-name-what-failed]`.
