+++
tag = "R:elapsed-time-is-a-nanotime-difference"
title = "Measure elapsed time with System.nanoTime(), and compare by subtracting"
error_class = "Computing a timeout or a duration from System.currentTimeMillis(), so that a clock correction ends it early, never, or below zero, or comparing two nanoTime values with < although the counter may wrap"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits kafka dedacd06e4; netty 985656314; tomcat 4e27e0086f, 363edc980c; jetty.project c34483e52b; flink 3c789bf937; elasticsearch ea7df12e5ea; grpc-java bd87b3f73 -- read 2026-12-23"
status = { kind = "partial", by = "type:Deadline + lint:RawClock", uncovered = "a time that arrives as a number from a file, a library or another host", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven Java projects had fixed one half of it or the other. In Tomcat a clock correction gave a query a negative duration, so the slow-query report left it out. The wrap was computed on JDK 25; no system clock was moved."
+++

The wall clock is set, corrected and stopped with the virtual machine. `nanoTime` only counts.

```java
long start = System.nanoTime();
work();
Duration took = Duration.ofNanos(System.nanoTime() - start);

if (System.nanoTime() - deadline >= 0) { ... }   // right
if (System.nanoTime() >= deadline) { ... }       // wrong once the counter has wrapped
```

* **Use `nanoTime` for timeouts, retries, rates and measurements.** `currentTimeMillis` and `Instant.now()`
  say when something happened, for a log or a person.
* **Subtract first, then compare with zero.** The value starts anywhere, also below zero, and may wrap.
  With a start 5 below `Long.MAX_VALUE`, `a < b` is false for a `b` 10 later, and `a - b < 0` is true.
* **0 is an ordinary value of it.** Do not use it for "not started".
* **Never store it or send it.** It means nothing in another process.
* **Expect a difference of 0.** The clock of the machine may be coarse. Do not divide by it unchecked.
* **For time that must survive a restart, store the wall-clock instant**, and accept that it may jump.
* **Pass the clock in** as a `LongSupplier`, and a test needs no `sleep`.

Failure-mode check: **if the clock were set back one hour now, what would this code do?**

Python and JavaScript say the same in `[R:a-datetime-carries-its-zone]` and
`[R:a-date-string-says-its-zone]`. No sentinel value: `[R:no-sentinel-values]`.
