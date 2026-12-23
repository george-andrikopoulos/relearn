+++
tag = "R:no-retry-loop-on-a-contended-path"
title = "A contended path completes in a fixed number of steps, or its worst case is unbounded"
error_class = "Writing a hot path shared by N writers as a compare-and-swap retry loop, so a writer's attempts grow with the writers present and contention sets its tail"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores); corrected 2026-12-23 on JDK 25, from a run of both pushes at 1 to 16 threads on x86"
status = { kind = "partial", by = "lint:HotPathRetries + lint:clippy.toml, compare_exchange", uncovered = "a contended path that nobody marked @HotPath", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 while introducing multi-producer queue work, when the low-latency domain was found to hold two rules -- both about how to reason about a mechanism -- and nothing at all about the mechanisms themselves. The reasoning rules say choose by measured cost and answer a requirement at its own layer; neither states what the measurement is supposed to find, so the domain could criticise a choice it had no vocabulary to make."
+++

On a path many writers contend for, prefer a structure whose writer side is a single
unconditional atomic operation over one that retries until it wins.

```rust
// Vyukov MPSC push: one exchange, which cannot fail.
let prev = self.head.swap(node, AcqRel);  // attempts: one, with 1 producer or 60
(*prev).next.store(node, Release);        // then the back-link

// Treiber push: compare-and-swap until this writer wins.
loop {
    let head = self.head.load(Acquire);
    (*node).next = head;
    if self.head.compare_exchange(head, node, Release, Relaxed).is_ok() {
        break;                            // attempts: no bound the code can state
    }
}
```

* **Make the writer side one unconditional atomic operation.** The Vyukov MPSC enqueue swaps the
  new node into the head with one atomic exchange, then stores the back-link. The exchange cannot
  fail, so it cannot be retried. The number of attempts is one, whether one producer is pushing
  or sixty.
* **Treat that as a bound on steps, not on time.** That difference is the whole of what this rule
  does and does not promise. Under contention, an exchange still has to take the cache line
  exclusively. The line can be in only one core's cache at a time, so sixty producers hammering
  it queue for it. The *time* for one enqueue grows with the number of contenders, even though
  the *step count* does not.
* **Choose the exchange because its worst case is a queue you can reason about, not because it is
  free.** Wait-freedom buys two things: the growth is linear, and every attempt makes progress. A
  retry loop has no such floor, and an unlucky writer can lose repeatedly. More contenders both
  lengthen each round and make losing more likely. So the tail grows faster than linearly, and
  has no bound the code can state.
* **Justify a Treiber-style CAS loop before using it.** It reads the head, builds the node,
  compares-and-swaps, and goes round again if somebody else got there first. Every individual
  operation is cheap. The structure is lock-free by the textbook definition, which guarantees
  that *the system* makes progress. It guarantees nothing whatever about *this writer*, which may
  lose arbitrarily many times.
* **Read lock-freedom as a property of the ensemble, and latency as a property of the
  individual.** Lock-freedom is a liveness property of the ensemble. The two are routinely
  confused, because the word "free" is doing work it was never asked to do.
* **Read the progress guarantee per role, never for the structure as a whole.** Vyukov's own
  summary is "wait-free and fast producers", and it is exact about producers. The consumer of the
  same queue is **obstruction-free**: a producer descheduled mid-push can hold it up. That is the
  algorithm's listed disadvantage, not a subtlety of it. A structure described by the guarantee of
  its best-served role gets adopted for the role it serves worst.
* **Report every producer-side latency with the producer count it was taken at.** This
  measurement trap is what makes this a rule rather than a preference. At two producers a retry loop's mean
  looks fine, because most attempts succeed first time. The tail moves first and moves faster, and then the
  mean goes too. Pushing without a pause on JDK 25 took 1.1 attempts at 2 threads, 2.3 at 8 and 5.1 at 16,
  with a worst case of 113. The mean was then 7 times that of the exchange, and the 99th percentile 20
  times. A benchmark at two producers and a production deployment at
  thirty-two are not the same experiment. A load test at a low producer count cannot see it.

Failure-mode check, before adopting any lock-free structure on a contended path: **how many times
can one writer go round before it succeeds, and what bounds that number?** If the answer is "in
practice, not many", the path is unbounded and nothing holds it.

* `[R:measure-cost-per-task]` is the general form: choose by what a mechanism actually costs,
  never by its reputation. "Lock-free" is exactly the kind of reputation it warns about.
* `[R:answer-the-requirement-at-its-layer]` is the sibling that catches the other half. A bounded
  producer path is a property of the algorithm. It does not survive being wrapped in something
  that allocates or takes a lock.
