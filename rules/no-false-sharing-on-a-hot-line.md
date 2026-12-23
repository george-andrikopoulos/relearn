+++
tag = "R:no-false-sharing-on-a-hot-line"
title = "Two hot values on one cache line contend without sharing anything"
error_class = "Placing independent values that different cores write within one cache line, so coherence serialises writes the program never made dependent, with nothing in the source to show it"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Ulrich Drepper, \"What Every Programmer Should Know About Memory\" (2007), §3.3 on cache coherency and §6.4 on multi-threaded optimisation; extended from commits disruptor bd5d7d8; tokio 5260a867, 38d1bcd9; aeron 5199e94d3, read 2026-12-23; extended from commits dpdk 1aa79b747b, a7ba9d0489, 0b765b4335; crossbeam 0f81a69, 4bb27db; ovs 15ba075d3, read 2026-12-23; measured with rustc 1.100.1 on a Ryzen 9 5950X, 2026-12-23"
status = { kind = "partial", by = "compiler:lines::separate_lines!", uncovered = "whether the fields named are all the fields that different cores write", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review. It belongs beside the queue rules rather than in general performance advice because the canonical instance is a queue: a producer writing the head and a consumer writing the tail, declared as adjacent fields, so the structure designed to let two threads avoid each other puts their two hottest writes on one cache line."
+++

Coherence is maintained per line, not per variable: 64 bytes on x86-64 and most ARM, 128 on
some Apple parts. Two independent counters declared next to each other occupy one line. A write
by core A invalidates core B's copy, and B's next write must fetch it back. The threads never
touch a common value and never take a lock. They pass one line back and forth, at the cost of a
cross-core transfer each time. Nothing in the source says "shared", which is why this survives
review. The code is correct, the design is correct, and the layout is the defect.

```rust
struct RingShared { head: AtomicUsize, tail: AtomicUsize } // adjacent: one line

#[repr(align(128))]                                        // see below for 64 or 128
struct Line(AtomicUsize);
struct RingPadded { head: Line, tail: Line }               // separated
```

* **Know which cache line each hot field lands on, and who writes each line.** Sharing a line is
  sharing, whatever the program thinks it is doing.
* **Look first at the head and tail of a queue.** This is the instance worth memorising, in the
  structure this domain keeps reaching for. In a ring buffer or queue, only producers write the
  head and only consumers write the tail. Declare them as two adjacent fields, and every enqueue
  invalidates the line the consumer reads its tail from. The queue was chosen so that two
  threads would not contend, and the field order gave the contention back.
* **Check the other reliable sites**: an array of per-thread or per-core counters indexed by
  id; a lock placed immediately before the data it protects; a flag beside the buffer it guards;
  any struct where a hot mutable field sits next to a hot read-only one. In that last case the
  readers are invalidated by every write, even though they never write.
* **Separate what different cores write.** In Rust, put `#[repr(align(128))]` on the field's
  wrapper type, or use `crossbeam_utils::CachePadded`.
  In C, pad either side. On the JVM, use `@Contended`. It does nothing unless
  `-XX:-RestrictContended` is set; miss that detail and the fix is a comment. To compile it you also need
  `--add-exports java.base/jdk.internal.vm.annotation=ALL-UNNAMED`.
* **Choose 64 or 128 for the machine, and measure.** Some processors fetch the next line as well, so two
  lines side by side still disturb each other. crossbeam aligns to 128 on x86-64 and aarch64, and DPDK adds
  a guard line after each per-core block. On a Ryzen 9 5950X two threads needed 1.64 ns for each write on
  one line, 0.51 at 64 bytes apart and 0.39 at 128. On another pair of cores 64 and 128 were equal.
* **Do not trust hand-written padding fields on the JVM.** Since JDK 15 it may place other fields between
  them. The Disruptor had to change its own (bd5d7d8). Measure with JOL.
* **Then verify the separation survived.** An allocator that returns a less-aligned block can
  drop the alignment. So can a `Vec` of padded elements whose base is not aligned, or a field
  the compiler reordered. `[R:verify-the-abstraction-compiled-away]` applies exactly: the padding
  is a claim about the emitted layout, so read the layout rather than the source.
* **Pad what is measurably contended, and nothing else.** Every padded field is cache the rest
  of the program does not get. A struct padded everywhere on principle trades a contention
  problem for a capacity problem. That is the same mistake, with better intentions.

Failure-mode check: **which line does each of these hot fields land on, and which cores write
that line?** If the answer needs a diagram of the struct, draw it. That diagram is the design.
