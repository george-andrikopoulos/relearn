+++
tag = "R:a-speculated-path-deoptimises-when-the-input-changes"
title = "A path optimised on yesterday's inputs deoptimises when today's arrive"
error_class = "Warming a JIT-compiled hot path on ordinary input alone, so an unusual input breaks what the compiler assumed and the path delivers its worst latency on that input"
home = { kind = "domain", name = "java" }
created = "2026-09-18"
origin = "codified"
source = "Aleksey Shipilev, \"JVM Anatomy Quarks\", on profile pollution, inlining and deoptimisation; HotSpot's uncommon-trap mechanism; corrected 2026-12-23 on JDK 25, from one run of a path warmed with and without the unusual input"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from a review of low-latency practice, and rehomed 2026-09-19 when the Java homing was examined. It was first written as low-latency doctrine carrying `applies_to = [\"java\"]`, on the reasoning that the error class is about a speculating runtime rather than a language's design discipline. That was wrong twice over. The test that settles it is whether the error class requires a latency requirement to exist or requires the JVM to exist: deoptimisation costs throughput as readily as latency and is invisible without a JIT, so the JIT is constitutive and the deadline is not. And the audience tag was doing no work the home does not already do -- `applies_to` decides whether a rule is emitted under a filter, never where it lands, so tagging a rule `java` creates no Java layer and never can. The practical difference is the whole point: `low-latency` is not a language, gets no globs, and is `OnRequest`, where `domain-java` attaches on reading any `.java` file."
+++

A JIT does not compile your code. It compiles a bet about your code, and the bet is settled at the
moment it stops being true.

HotSpot compiles on profile, and each assumption gets a cheap guard:

| The profile says | So the compiled code |
|---|---|
| this call site has seen one receiver type | inlines it |
| this branch has never been taken | does not contain it |
| this field has never been null | skips the check |
| no subclass has been loaded | assumes there is none |

When a guard fails, the frame is deoptimised: an uncommon trap, interpreter frames rebuilt from the
compiled ones, interpreted execution, and a wait to be recompiled with the new profile.

The assumptions break when the input changes: the unusual order type, the first exception of the day, a
new venue's message format, a second implementation of an interface loaded at hour six. So the path's
worst latency lands on its least ordinary event, which is generally the event that mattered most.

* **Warm the path with the unusual cases as well as the common ones.** A warm-up built only from
  typical traffic produces a profile that typical traffic confirms and atypical traffic destroys. Load
  tests with average traffic reproduce none of this.
* **Keep hot call sites monomorphic, on purpose.** A megamorphic interface call on the hot path is a
  permanent inlining barrier, not a one-off trap.
* **Load the classes the path will need before the path is live.**
* **Treat a lambda or a dynamic call site added to a hot path as a new profile**, to be earned again.
* **Leave JFR on to record deoptimisations.** They are silent by default: nothing is logged, no metric
  moves, and the only trace is a latency outlier that looks like a collection pause or a scheduling
  delay. `-XX:+PrintCompilation` also says what happened, at more overhead. So does
  `-XX:+UnlockDiagnosticVMOptions -XX:+TraceDeoptimization`; without the first flag the JVM does not start.
* **Expect the first unusual input to cost a thousand times the usual one.** A path of 100 ns took 178 µs on
  its first negative number. Warmed with both kinds it took 2 µs.

Failure-mode check: **what has the JIT assumed about this path, and what happens the first time one of
those assumptions is false?** If nobody knows what was assumed, that is the finding. The assumptions
are readable, and reading them is the work.

Matching the warm-up to the traffic is `[R:a-measurement-matches-the-regime-it-reports]`.
