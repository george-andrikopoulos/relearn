+++
tag = "R:transient-state-is-not-a-terminal-state"
title = "A window between two stores is not a state the reader may act on"
error_class = "Treating the gap between a lock-free writer's two stores as a settled answer, so a published item waits until something unrelated wakes the reader"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores; and grivet/mpsc-queue, a C11 implementation whose poll() splits the window out as MPSC_QUEUE_RETRY"
status = { kind = "partial", by = "type:PollState + type:mpsc::Pop, an exhaustive match + lint:clippy::wildcard_enum_match_arm", uncovered = "a queue of your own that still answers null for both states", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 alongside the producer-side rule, from the same review that found the low-latency domain holding two reasoning rules and no mechanism vocabulary. This is the half of the Vyukov MPSC queue that its own reputation hides: the algorithm is cited for a wait-free producer, and the consumer-side obligation that pays for it is left in the reader's hands without being named."
+++

When a writer publishes in two steps, the reader can see the middle. The Vyukov MPSC enqueue
is an exchange followed by a store. The new node becomes the head first. Only then does the
previous node learn to point at it. Between those two instructions the queue is fully populated
and partly unreachable. A consumer walking from the tail finds a successor link that is still
null. That null means *not yet linked*, not empty. The producer that owns the gap is a handful
of cycles from closing it.

```text
next == null, tail == head   drained            the caller may park
next == null, tail != head   producer mid-push  spin briefly, return "not yet", or both
```

* **Decide what the middle means before writing the read path.** Never let it share a return
  value with a settled state; give it its own.
* **Never answer "empty" from the window; spin, or answer "not yet".** A consumer that returns
  "empty" there has not merely returned early. It converts a few nanoseconds of writer-side latency into
  however long it takes for something else to wake it up. If it parks on that result, the item
  sits in a queue that already contains it.
* **Prevent it now, because it is expensive to find later.** The symptom is an occasional
  multi-millisecond delivery in an otherwise microsecond system. It reproduces under contention
  and vanishes under a debugger.
* **Price the misread at the cost of a wake, not the window's width.** The exchange rate is what
  makes this expensive rather than untidy. Waking a parked thread is a futex into the kernel and
  a scheduler decision that need not be immediate. The thread then restarts with cache, TLB and
  branch predictors belonging to whatever ran in the meantime. That costs single-digit
  microseconds at best, and tens to hundreds under load. An enqueue costs tens of nanoseconds. So
  the misread costs three orders of magnitude more than the entire queue.
* **Design the consumer's behaviour on an empty queue; do not default it.** It is a design
  decision in its own right:
  * Pure spinning gives the lowest and most predictable delivery latency, and costs a whole
    core. On a hyperthreaded sibling it steals issue slots, so an idle spinner can slow the
    producer it is waiting for. Spinning on a core the producer also runs on is worse than
    parking outright.
  * Pure parking costs nothing while idle, and pays the wake on every item.
  * Between them sit spin-then-yield, and spin-briefly-then-park. For spin-briefly-then-park,
    size the spin window to the observed inter-arrival gap. That is usually the right answer
    for bursty arrivals: the burst is served at spin latency, and the quiet period costs nothing.
* **Decide whether spinning is affordable at the machine's layer.** It is a question about the
  machine's core budget and isolation, not about the consumer's code
  (`[R:answer-the-requirement-at-its-layer]`).
* **Spin through "not yet", and park only on "drained".** "Not yet" resolves in nanoseconds.
  "Drained" is the state that might last. A consumer that tells them apart takes the cheap option
  for the one and the expensive option for the other.
* **Distinguish the two cases explicitly.** If the successor is null *and* the tail is the head,
  the queue is genuinely drained. If the successor is null and the tail is not the head, a
  producer is mid-push. Then spin briefly, return a distinct "not yet" answer, or both. Do not
  return the value you return for drained. The caller's correct response differs in each case,
  and a shared return value makes choosing impossible.
* **Name the window in the return type, as `grivet/mpsc-queue` does.** This rule is deliberately
  stronger than the reference implementation. The evidence is that the reference was corrected
  downstream. Vyukov's own `mpscq_pop` reaches exactly this fork, `mpscq_node_t* head =
  self->head; if (tail != head) return 0;`, and returns the same `0` it returns for drained. He
  documents the consequence rather than fixing it, as the algorithm's single listed disadvantage:
  *"Push function is blocking wrt consumer. If producer blocked in (*), then consumer is blocked
  too."* The null is load-bearing and uninformative at the same time. A later C11 implementation
  of the same algorithm, `grivet/mpsc-queue`, splits the return into `MPSC_QUEUE_ITEM`,
  `MPSC_QUEUE_EMPTY` and `MPSC_QUEUE_RETRY`. The third value is this window, given a name. Do that.
* **Use the precise vocabulary, so the window is found in a specification rather than in a
  debugger.** The queue is **serializable but not linearizable**. Insertions are consistently
  ordered across producers. But an insertion is two memory transactions, so the state can be
  found inconsistent *within* the series. The consumer is **obstruction-free, not wait-free**: its
  progress depends on another thread's. The headline "wait-free producers" conceals that
  asymmetry.
* **Apply the same remedy wherever a commit is not a single instruction**: a two-phase update, a
  length written after a payload, a version counter bumped after the data it protects. The
  general form is a reader acting on a state the writer never intended to publish. Make the
  intermediate state nameable, then refuse to let it alias a terminal one.

Failure-mode check, for any structure whose publication is more than one store: **what does a
reader see between them, and which of my return values is it currently sharing?**

`[R:no-sentinel-values]` in a concurrent setting: "empty" and "a writer is in the window" are two
states, and collapsing them into one null is exactly the sentinel that rule forbids.
