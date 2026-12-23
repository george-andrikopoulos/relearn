+++
tag = "R:allocated-is-not-resident"
title = "Memory that has never been touched is not yet memory"
error_class = "Treating a successful allocation as usable memory, so the first write to each page faults on the latency-bounded path instead of at startup"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Ulrich Drepper, \"What Every Programmer Should Know About Memory\" (2007), on demand paging and the cost of a first touch"
status = { kind = "partial", by = "pack-test:HotJvm.require + pack-test:usage::Resident, assert_resident", uncovered = "memory outside the Java heap", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review, split out of the allocation rule rather than left as its closing paragraph. The two are separable and the distinction is the point: a path can satisfy `no allocation on the hot path` completely and still fault on its first message, because the two rules are about different moments -- one about calling the allocator, one about the memory the allocator already returned."
+++

Pre-allocating is not preparing. A successful allocation buys address space. The page arrives on
first touch, and the touch is what costs.

`malloc` and `mmap` hand back virtual addresses. Physical pages are supplied lazily. The first
write to each page traps into the kernel, which finds a frame, zeroes it and maps it. It zeroes
the frame because the previous tenant's data must not leak.

```text
Startup:   allocate a one-gigabyte buffer      not yet written
Hot path:  first pass of writes over it        roughly a quarter of a million
                                               page faults, one per page
Check:     no allocation on the hot path       satisfied: nothing called the
                                               allocator, and it measures the
                                               wrong thing
```

* **On a path with a deadline, write to every page the path will touch, at startup**, before any
  real work arrives. The touch must be a write. A read of an untouched page may be served by the
  shared zero page, and proves nothing. On the JVM, `-XX:+AlwaysPreTouch` does this for the heap.
  It is worth the slower startup precisely because it moves the cost off the path that has a
  bound.
* **Then pin it: `mlockall(MCL_CURRENT | MCL_FUTURE)`, and no swap on the box.** Residency is not
  permanent once achieved. Pages can be reclaimed under memory pressure, or swapped. A long-lived
  process that touched its buffers at startup and then left them idle can fault again, on a path
  that has been fault-free for a week. So the remedy has two halves. Doing only the first is a
  common and expensive mistake.
* **Touch from the thread that will own the memory, not from the thread doing the setup.** On a
  multi-socket machine the first write also decides *placement*: a page is allocated on the node
  of whoever faults it. The obvious way to satisfy this rule is one loop in the initialisation
  thread, walking every buffer. That puts every page on that thread's node. A worker pinned to
  the other socket then reads all of it across the interconnect, at roughly twice the local
  latency. The path is now fault-free and entirely remote: a slower steady state, bought with a
  faster first message.
* **Pin the owning threads first, then let each of them touch what it will use.**
* **Make huge pages their own decision, not a default.** They change the arithmetic in both
  directions. Fewer, larger pages mean fewer faults and less TLB pressure, but each fault is
  bigger. Transparent huge pages bring a defragmentation path that can stall a thread for
  milliseconds at exactly the wrong moment.
* **If you choose huge pages, prefer explicit ones reserved at boot to leaving THP on `always` and hoping.**
  Explicit huge pages avoid that stall. Leaving THP on `always` and hoping is the shape this
  domain keeps having to name.

Failure-mode check: **has every page this path will touch been written to, by the thread that
will read it, and what stops it being reclaimed?** It is three questions. Answering only the
first leaves a system that is fast until it goes idle. Answering only the first two leaves one
that is fast on a single socket.

`[R:no-allocation-on-the-hot-path]` is the sibling, and neither subsumes the other. That one is
about entering the allocator; this one is about the memory the allocator already returned.
`[R:answer-the-requirement-at-its-layer]` is why the remedies are all a memory policy, a lock or
a boot parameter: no choice of container or crate reaches this.
`[R:no-stall-inside-a-publication-window]` is where it bites hardest. A page fault taken between
a writer's two stores holds the window open for its whole duration.
