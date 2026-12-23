+++
tag = "R:no-coordinated-omission"
title = "A load generator that waits for the system deletes the system's worst latencies"
error_class = "Measuring latency with a closed-loop generator that waits for each response, so it stalls with the system and omits the worst samples the measurement exists to find"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Gil Tene, \"How NOT to Measure Latency\"; and HdrHistogram's recordValueWithExpectedInterval, which exists to correct it"
status = { kind = "partial", by = "type:OpenLoop + lint:RawHistogram + type:open_loop::Due + lint:clippy.toml, Instant::elapsed", uncovered = "a load generator outside this code, and samples kept without HdrHistogram", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 during a review that decomposed low-latency practice into error classes. It is the highest-value rule the review produced, on the ground that its failure yields a confidently wrong number rather than a visibly bad one -- nothing else in a normal process catches it, because every part of the process is reading the same corrupted measurement."
+++

A closed-loop generator sends a request, waits for the response, then sends the next. It is the
natural way to write one, and it measures the wrong thing. When the system under test stalls, the
generator stalls with it. The figure it reports is then not a percentile of the system's
behaviour.

```text
Intended rate: one request every 10ms.   The system stalls for one second.
Closed loop:   issues one request in that second, records one sample of 1000ms.
Open loop, or a real user population:  issues a hundred.
               The first waits 1000ms, the next 990ms, the next 980ms, down to the last.
               The stall's true contribution: a hundred samples averaging about 500ms.
```

The error is neither small nor noisy. Ninety-nine of the hundred worst samples were never taken,
so they cannot appear at any percentile. The tail is the only part of the distribution anyone
asked about. It is computed over a sample set with the bad events systematically removed. That
is how "the 99.9th percentile is 2ms" and "the 99.9th percentile is 800ms" can both be
measurements of the same system on the same afternoon.

Three properties make it worse than ordinary measurement error. They are why it needs a rule, not
care:

* **It is systematic, not random.** Running longer, repeating the experiment, or averaging across
  runs does not reduce it. Every run omits the same events for the same reason.
* **It always flatters.** The bias has one direction. A number that is wrong in an unknown
  direction invites suspicion; a number that is always optimistic gets believed.
* **It scales with the badness it hides.** The worse the stall, the more samples the generator
  fails to take. So the measurement degrades fastest exactly where the system does.

The actions:

* **Before reporting any latency figure, ask: when the system under test stalls, does my load
  generator stall with it?** If it does, the figure is not a percentile of the system's
  behaviour.
* **Drive load open-loop, at a stated rate.**
* **Record each request's latency from the time it was due to be sent**, not from the time the
  generator got round to sending it.
* **Where a closed-loop harness cannot be replaced, correct the recording.**
  `recordValueWithExpectedInterval` exists for precisely this. It is not an optional refinement.
* **Report the intended rate beside the percentile.** A tail latency with no load attached to it
  is not a measurement of anything. `[R:no-retry-loop-on-a-contended-path]` makes the same point
  about producer counts.

Failure-mode check: **what stops my instrument from taking a sample, and would it stop at the
moments I care about?**

`[R:measure-the-claim-not-a-subset]` is the near neighbour, and the two are deliberately separate.
There, an analyst measures a narrower set than the claim covers and manufactures a discrepancy;
the remedy is to state the scope. Here the instrument silently deletes samples while the analyst
does everything right. The scope looks identical, and the remedy is in the harness, not in the
reasoning. Both are one family, a subset wearing the whole, with a different mechanism and a
different fix.
