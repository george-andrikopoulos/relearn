+++
tag = "R:profiler-samples-where-it-can-stop"
title = "A sampling profiler reports where it was allowed to stop, not where the time went"
error_class = "Reading a sampling profile as where time went, when the profiler samples only where the runtime lets it stop, so time in unsamplable code goes to whatever runs next"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "The Java safepoint-bias literature (Nitsan Wakart, Psy-Lob-Saw); async-profiler's rationale for AsyncGetCallTrace over JVMTI stack walks; corrected 2026-12-23 on JDK 25, from a run of one counted loop under four collectors"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review as the coordinated-omission rule, and paired with it deliberately. Both are instrument defects that produce a confident number rather than an obviously broken one, and in both cases every downstream step of an ordinary process is reading the corrupted output and agreeing with it."
+++

A sampling profiler does not interrupt a thread wherever it likes. It stops it where stopping is
legal. On a managed runtime that means a safepoint: a poll the JIT inserted at a method return, or
at a back-edge it could not prove bounded.

```java
for (int i = 0; i < n; i++) sum += a[i];   // counted int loop: no safepoint poll under Parallel or Serial GC
```

A counted `int` loop is exactly the shape the JIT proves bounded. Whether it holds a poll depends on the
collector. G1, ZGC and Shenandoah turn on `UseCountedLoopSafepoints` and stop about every 1000 turns.
Parallel and Serial do not, and a small container gets Serial by default. There a thread inside the loop
cannot be sampled. The sampler waits until it leaves, and attributes the time to whatever runs next.

On JDK 25, `Thread.getStackTrace` looked 200 times at a thread that spent all its time in one 60 ms loop.
Under G1 it named the loop 200 times. Under Parallel it named the caller 200 times, and each look waited
67 ms.

The result is not a blurred picture. It is a picture of a different program. The method consuming
most of the wall clock can appear nowhere in its own profile, while the small method after it
appears to dominate.

* **Before acting on a profile, ask what the profiler was able to sample.** Then assume that
  everything it could not sample is missing from the answer.
* **Do not sample more often or run longer to fix it; change the instrument.** That is the remedy
  people reach for, and it does nothing. The bias is deterministic: the same code is unsamplable
  on every run, so more samples means more samples of the same lie. This is the shape
  `[R:verify-ordering-on-the-weakest-target]` names in a different domain. The defect is not rare
  in the instrument; it is absent from it, and repetition cannot find what the instrument cannot
  represent.
* **Choose the instrument by where it can sample, and name it beside any profile that decides
  something.**
* **On the JVM, a sampler built on `AsyncGetCallTrace` (async-profiler) samples from a signal
  handler.** It takes its sample there rather than at a safepoint, which is the whole reason it exists.
  Hardware PMU sampling via `perf` with a JIT symbol map is the same argument one layer down.
* **JFR samples outside safepoints as well.** It found the same loop under both collectors, and it is in
  the JDK.
* **Print the flag before you argue about it**: `java -XX:+PrintFlagsFinal -version`, with your own options.
* **Treat any profiler that walks stacks through JVMTI or `Thread.getStackTrace` as
  safepoint-biased by construction.** That includes most IDE-bundled and APM profilers. It is not
  useless. It answers a different question than the one being asked of it.
* **Outside a managed runtime, apply the same structure under different names.** A signal-based
  sampler cannot sample where signals are blocked or deferred. An instrumenting profiler changes
  the code it measures, so its inlining decisions differ between the profiled build and the
  shipped one.

Failure-mode check, before believing any profile: **where can this profiler not take a sample, and
what would code living there look like in its output?** It would look like the code that runs
immediately afterwards, which is indistinguishable from a real finding.

`[R:measure-cost-per-task]` is the general form, measure rather than assume. This rule is the case
where measuring is not sufficient, because the measurement itself carries the assumption.

`[R:no-coordinated-omission]` is the sibling in this domain. There the instrument fails to take
samples during the events that matter; here it fails to take them in the code that matters.
