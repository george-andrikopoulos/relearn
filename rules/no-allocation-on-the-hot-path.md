+++
tag = "R:no-allocation-on-the-hot-path"
title = "A latency-bounded path does not enter the allocator"
error_class = "Calling the general-purpose allocator on a path with a stated latency bound, directly or indirectly, so the path's worst case becomes the allocator's slow path"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
status = { kind = "partial", by = "lint:HotPathAllocates + lint:HotPathLeaves + pack-test:Allocation + pack-test:alloc_count::Counting + compiler:a no_std crate without alloc", uncovered = "a hot path that nobody marked @HotPath", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review. It is the rule that turns the other three from properties of an algorithm into properties of a system: a wait-free producer wrapped in a per-message allocation is not a wait-free producer, and the enclosing code is where that is lost, which is why an intrusive queue takes a node the caller already owns instead of allocating one."
+++

A path with a latency bound owns its memory before the path starts. A bound you can state about
an algorithm is a bound on the algorithm. Allocation is how it stops being a bound on the
program.

```rust
fn encode(m: &Msg) -> Vec<u8>                 // returns an owned buffer: allocates
fn encode(m: &Msg, out: &mut [u8]) -> usize   // writes into the caller's buffer
```

* **Allocate before the path starts, not on it.** The fast path of a modern allocator is a few
  nanoseconds and a handful of instructions. Its slow path takes a lock, refills an arena, asks
  the kernel for pages, faults them in on first touch, or, on a managed runtime, stops the application. These
  are not rare events that an average can absorb. They are the tail, and the requirement was
  written about the tail.
* **On a managed runtime, govern the path by the allocation rate it sustains, not by the
  collector's advertised pause.** A concurrent collector does not remove the cost; it changes
  what you pay and when. ZGC and Shenandoah move the bulk of the work off the stop-the-world
  pause. That is why their pause figures are quoted in sub-milliseconds, and why readers then
  take those figures to mean "allocation is free here". They are not the same claim.
* **Count the collector's concurrent cost and its allocation stalls.** The collector now runs
  alongside the application. It competes for cores and memory bandwidth with the path that has
  the deadline. When the allocation rate outruns what it can reclaim concurrently, it stalls the
  allocating thread until it can. That allocation stall does not appear in the pause metric at
  all. Quoting the pause is the managed-runtime instance of `[R:measure-the-claim-not-a-subset]`:
  a real measurement of one thing, offered against a claim about another.
* **Use an intrusive queue, and keep its API from boxing each message.** In an intrusive queue
  the node is a field inside the caller's message, already allocated and already resident. So
  enqueue stores pointers and never asks anyone for memory. That is why a lock-free queue worth
  using is intrusive. An API that boxes each message undoes the queue's entire argument, and
  every benchmark of the queue itself stays intact. This is
  `[R:answer-the-requirement-at-its-layer]`: the requirement is held one layer above where it
  was measured.
* **Look for allocation that never says the word.** Each of these allocates: a vector that
  grows, a hash map that rehashes, a formatted log line, a boxed closure, a trait object
  returned by value, a collected iterator, an error type that carries a `String`. In Java, every
  one of those, plus autoboxing and varargs.
* **Make allocation fail loudly instead of relying on memory.** The control cannot be "remember
  not to allocate". Pre-size every collection, and assert that its capacity never changes. Take
  the buffer as a parameter instead of returning an owned one. Where the platform allows it,
  install an allocator that aborts when called from a thread marked hot. A path that cannot
  allocate without failing loudly is `[R:prefer-by-construction]`. A path that is merely meant not to
  allocate is prose.
* **Pre-fault and lock the pages too, as a separate argument.** It is the same argument one level
  down, and it must be made separately. Memory that is allocated but never touched is not
  resident. So the first write on the send path is a page fault, whether or not anything called
  the allocator.

Failure-mode check, for every call on a bounded path: **what does this do when the allocator
takes its slow path, and what proved this cannot reach the allocator at all?**
