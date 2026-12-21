+++
tag = "R:no-stall-inside-a-publication-window"
title = "A writer that can be stopped mid-publication makes the reader's latency the scheduler's"
error_class = "Publishing with two stores from a thread that can be cancelled, preempted, paused at a safepoint or faulted between them, so a blocked reader waits for whatever stopped the writer, bounded by the scheduler, the collector or the page cache, not the algorithm"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores)"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-09-18 after reading Vyukov's original pages, and the reason it exists is the reason it is worth recording. Four rules had already been drafted that day from the same material discussed second-hand, and all four took the reader's side of the two-store window -- how a consumer must interpret what it sees. The primary source states the writer's side as the algorithm's single listed disadvantage, `Push function is blocking wrt consumer. If producer blocked in (*), then consumer is blocked too`, and a later C11 implementation of it spells out the consequence: producers cannot be cancelled mid-insertion without risking consumer deadlock. Reading the source produced an error class the derived discussion had not contained."
+++

Before you adopt a structure whose publication is two stores, name everything that can stop
the writer between them. The reader's worst case is however long that lasts.

The window is the one the reader-side rule describes, seen from the other end. A producer in
Vyukov's MPSC queue performs the exchange. At the point his source marks `(*)`, it has become
the head, and the previous node does not yet point to it. If the producer is stopped there, the
consumer cannot reach an item that is already in the queue. His own summary is blunt: *"If
producer blocked in (*), then consumer is blocked too."*

```rust
let prev = head.swap(node, AcqRel);    // store 1: node is now the head
// (*): a producer stopped here leaves the consumer unable to reach node
(*prev).next.store(node, Release);     // store 2: node is now reachable
```

So the consumer's latency bound is not a property of the queue. It is a property of whatever
can suspend a producer inside the window:

* Cancellation. A thread cancelled inside the window never closes it. The item is unreachable
  permanently, not slowly: this is a deadlock, not a delay.
* Preemption. The producer loses its timeslice, or a higher-priority thread takes the core. The
  consumer waits for the producer to be scheduled again.
* A safepoint or a collection pause. On a managed runtime the runtime stops the producer, not
  anything in the code. The window is held for the whole pause.
* A page fault on the node's own memory. That is why `[R:no-allocation-on-the-hot-path]` and its
  pre-faulting paragraph are load-bearing here, not merely adjacent.
* Migration, steal time, a debugger, a signal handler that runs long.

The remedies are all at the systems layer, and that is the point.

* **Enqueue only from a thread that cannot be cancelled, and keep insertions outside
  cancellable sections.** The C11 implementation of this algorithm says exactly this. It
  recommends a cooperative threading model instead.
* **Never enqueue from a signal handler, a finalizer, or any context the runtime may stop.**
* **Run producers at no lower priority than the consumer, or schedule cooperatively, or both.**
  Priority inversion is the sharp case, because the usual remedy is unavailable. A low-priority
  producer stopped in the window holds up a high-priority consumer: the textbook shape. But
  there is no lock, so there is no priority-inheritance protocol to enable. Nothing in the
  structure can be handed a priority. The mitigation must be arranged outside the algorithm, or
  it does not exist.
* **Read "lock-free" as the loss of the inversion remedy, not as immunity to inversion.** The
  label reliably reads as "immune to inversion". Here it is the opposite: it removes the
  mechanism that would have solved it.
* **Give producers a priority and an affinity that bound how long they can be off-core, and
  state the bound.**
* **Where the reader has a hard deadline, prefer a structure whose publication is a single
  release store, and pay for it in capacity.** One such shape is a bounded slot array with a
  sequence counter, as in Vyukov's own bounded MPMC queue. An unbounded queue with a two-store
  publication trades a memory bound for a latency bound. Make that trade on purpose.

Failure-mode check: **what can stop this thread between the two stores, and what is the reader's
latency while it is stopped?** Ask it before a two-store publication goes on a path with a
deadline. If the answer names the scheduler or the collector, the deadline is held by neither.

`[R:answer-the-requirement-at-its-layer]` is why none of the remedies above is a library
choice. Each is a priority, an affinity, a threading model or a page residency decision, and
swapping the queue implementation answers none of them.
`[R:no-retry-loop-on-a-contended-path]` is what the window bought, a wait-free producer. This
rule is the invoice.
`[R:transient-state-is-not-a-terminal-state]` is the reader's obligation inside the same window.
Satisfying it is necessary, and does nothing whatever about a writer that has stopped.
