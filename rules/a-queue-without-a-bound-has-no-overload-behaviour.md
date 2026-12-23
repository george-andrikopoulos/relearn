+++
tag = "R:a-queue-without-a-bound-has-no-overload-behaviour"
title = "An unbounded queue converts overload into latency instead of refusal"
error_class = "Leaving a queue unbounded where consumption can fall behind production, so sustained overload makes every item late instead of refusing some promptly, until memory or the deadline fails"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Little's Law (J. D. C. Little, 1961): L = lambda W, so for a queue that never refuses, wait grows without bound once arrival rate exceeds service rate"
status = { kind = "partial", by = "lint:UnboundedQueue + lint:clippy.toml, unbounded constructors + type:queue::bounded", uncovered = "a list used as a queue under a lock, and whether the bound is small enough", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review, and it is the rule that argues against the structure the other queue rules recommend. Vyukov's MPSC is unbounded and lists that as an advantage -- correctly, for producer-side cost. Unboundedness is not free elsewhere, and the place it is charged is the consumer's deadline."
+++

Decide what the queue does when consumption falls behind production. Growing is not a decision.

```text
L = lambda W   =>   W = L / lambda
unbounded L    =>   unbounded W
```

Queue depth is latency. That is Little's Law, not a heuristic. With arrivals at rate lambda and
mean queue length L, the mean wait is L/lambda, so an unbounded L is an unbounded wait. A queue
with no capacity limit therefore has no latency limit. Nothing holds a latency requirement stated
anywhere upstream of it.

The failure has a shape that makes it late to diagnose. Producers never block, so nothing upstream
reports a problem. Throughput looks correct, because every item is eventually processed. The only
symptom is that latency climbs monotonically. By the time it is visible, the backlog is doing work
nobody wants. Every item consumed is already stale, so capacity goes on answers to questions whose
moment has passed. That is why the system does not recover when load returns to normal. It must
drain first, at the same rate that fell behind.

* **Bound the queue, and choose the behaviour at the bound.** Four behaviours are legitimate. The
  choice is a domain decision, not a technical one.
* **Block the producer** for real backpressure. The slowest consumer sets the rate for everyone,
  and the pressure propagates to whoever can actually shed it. It is wrong where the producer must
  not be stopped, the regime `[R:no-stall-inside-a-publication-window]` is about.
* **Drop the oldest** for market data, sensor readings and telemetry. A stale tick has negative
  value, and the newest is the only one worth having.
* **Drop the newest** where the backlog is a fair queue and latecomers have not been promised
  anything.
* **Reject, and say so,** for order entry and anything whose fate a caller must know. A silently
  dropped order is worse than a refused one by the whole width of the trust the caller placed in
  the call.
* **Do not leave the choice unmade; make one of the four.** Not choosing selects a fifth behaviour
  that nobody would choose deliberately. The queue absorbs everything, degrades every item's
  latency equally, and eventually fails by exhausting memory. On a managed runtime it may fail
  instead by a collection pause the backlog itself causes. That pause slows the consumer further.
  It is the closest thing in production to a feedback loop with the wrong sign.
* **Keep a queue unbounded only where the bound genuinely lives elsewhere, and say which, in the
  code, next to the queue.** Either its producers are rate-limited upstream, or its consumer is
  provably faster than any possible arrival rate. An unbounded queue with a stated reason is a
  decision. One without a reason is the absence of a decision, wearing the same shape.

Failure-mode check: **if consumption falls behind production for ten seconds, what does this queue
do and who finds out?** If the answer is "it grows" and "nobody", there is no overload behaviour
here, only an overload symptom waiting.
