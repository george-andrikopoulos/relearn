+++
tag = "R:a-map-function-leaves-the-map-alone"
title = "The function you give computeIfAbsent does not touch the map"
error_class = "Loading, recursing or cleaning up inside computeIfAbsent, compute or merge, so that the function changes the map it is running in, throws Recursive update, or waits for a key that another thread holds"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits spring-framework f5d36aa47a; trino 8a6390c245; pulsar 344905f136; junit5 f29de38d1; elasticsearch b154c843065 -- read 2026-12-23"
status = { kind = "partial", by = "type:OnceMap + lint:MapFunctionTouchesMap + lint:MapFunctionRunsForeignCode", uncovered = "a function that reaches the map through a field or another class, or waits for a key another thread holds", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five Java projects had fixed it. In Spring it depended on two bean names falling into the same part of the map. The example and the claims were run on JDK 25."
+++

`ConcurrentHashMap` runs your function while it holds the lock on that part of the table.

```java
Long fib(int n) { return n < 2 ? n : memo.computeIfAbsent(n, k -> fib(k - 1) + fib(k - 2)); }
// ConcurrentHashMap: IllegalStateException: Recursive update.  HashMap: ConcurrentModificationException

Long fib(int n) {
    if (n < 2) return (long) n;
    Long known = memo.get(n);
    if (known != null) return known;
    long v = fib(n - 1) + fib(n - 2);      // worked out first, outside the map
    memo.putIfAbsent(n, v);
    return v;
}
```

* **Work the value out first, then call `putIfAbsent`**, where doing the work twice does no harm.
  Where the value is an object that others share, use what `putIfAbsent` returns: if it is not null, another
  thread won, and yours is not in the map.
* **Where the work may run only once, store a future.** Put a new `CompletableFuture` with `putIfAbsent`; the
  thread that won completes it, outside the map. The same key asked for again inside its own load still
  waits for itself.
* **It fails only for some keys.** Two keys clash when they share a bin, so a test with other names passes.
* **Two threads can stop each other.** One computes key 1 and asks for 2, the other computes 2 and asks for
  1. Both stood still, with no exception.
* **A slow function blocks other keys.** A `put` of a different key waited the full 500 ms of a load.
* **A callback on a future that is already complete runs at once**, inside your function. A cleanup that
  removes the key then fails unseen, and the failed future stays in the map. Pulsar moved its cleanup to
  `exceptionallyAsync`.
* **Keep to the value.** `map.merge(k, 1, Integer::sum)` and `computeIfAbsent(k, x -> new ArrayList<>())` are
  what these methods are for.

Failure-mode check: **does this function, or anything it calls, reach the same map or wait for a thread?**

The general rule is `[R:only-your-own-code-runs-under-a-lock]`.
