+++
tag = "R:a-measurement-matches-the-regime-it-reports"
title = "A measurement states whether it ran warm or cold, and matches production"
error_class = "Timing a path in a thermal or cache regime other than production's, warm for cold or cold for warm, so the number reported is one no user experiences"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "JMH and its samples (Aleksey Shipilev), whose existence is the standing claim that a hand-rolled microbenchmark on the JVM is wrong by default"
status = { kind = "partial", by = "lint:BenchmarkRegime + type:measure::Measured<Warm> for a Budget<Cold> + pack-test:machine::Ready refuses", uncovered = "whether the regime a benchmark states is the one production has", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review. It is stated in both directions deliberately -- the forgotten warm-up is the well-known half and is caught in review; the unwanted warm-up is the half nobody calls a mistake, and it is how a path that is cold every time it matters comes to be reported by its warm number."
+++

A measurement ran either warm or cold, and so does production. Two errors live here, and only one
of them has a reputation.

```text
Production:  a path that runs once a minute; a market-open burst into cold code;
             an error handler's first run of the day
Measured:    after the warm-up was discarded
Reported:    a warm figure no user will ever see
```

* **State which regime the measurement ran in, and check that it is the regime production runs
  in.** The rule is a scope match rather than a procedure. Say which regime was measured, say
  which regime production is in, and show they are the same.
* **Where production is warm, do not report a cold first execution.** A first execution runs
  interpreted or from cold instruction cache, with an untrained branch predictor and unpopulated
  page tables. On a managed runtime it has no compiled code at all. The figure can be one to two
  orders of magnitude worse than the steady state. It describes the warm-up rather than the work.
* **On the JVM, use a harness rather than a hand-rolled timing loop.** The escalation there is
  staged: interpreter, then C1, then C2, with on-stack replacement for long-running loops. It
  takes thousands of iterations. That is why a hand-rolled timing loop is wrong by default, and
  why a harness exists.
* **Where production is cold, keep the warm-up: it is the measurement.** This half gets no
  attention, because discarding warm-up looks like rigour. A path that runs once a minute is never
  warm. A market-open burst arrives into cold code. An error handler runs for the first time that
  day at the worst possible moment. For each of those, the warm figure is a number no user will
  ever see. The discarded warm-up *is* the production behaviour. Discarding it there is not
  hygiene; it deletes the measurement.
* **Where production is genuinely both, report two numbers.** A steady stream with cold bursts
  needs two measurements and two reported numbers. Do not average them into one meaningless
  figure.
* **Treat discarding warm-up as a scope decision, and take it deliberately.** This is
  `[R:measure-the-claim-not-a-subset]` applied to time rather than to a set. The warm-up samples
  are a subset. A scope decision taken by reflex manufactures a wrong number with the authority of
  having been measured.

Failure-mode check: **is the production path warm or cold when it matters, and which did I
measure?** If the benchmark discarded the first N iterations, name what production has that
corresponds to those iterations. If nothing does, the discarded part was the answer.

Two neighbours, deliberately separate:

* `[R:no-coordinated-omission]`: the instrument fails to take samples during the events that
  matter. Here the instrument takes them in the wrong regime.
* `[R:verify-the-abstraction-compiled-away]`: the optimiser removed the work the benchmark was
  timing. That is a warm measurement of nothing at all.
