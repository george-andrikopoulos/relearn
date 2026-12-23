+++
tag = "R:verify-ordering-on-the-weakest-target"
title = "Memory ordering is verified on the weakest architecture it ships to"
error_class = "Verifying an atomic ordering only on a strongly-ordered processor, where a wrong one runs like the right one, so tests pass on code that reorders where it ships"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Commits crossbeam b66094e; mimalloc 5c2ca7d2, 98d2fcea, 1d7e5875; tokio d4fb4bb9 -- read 2026-12-23, for what was added that day; extended from commits dpdk cd02f9c247; tokio-uring 13f7409, read 2026-12-23; loom 0.7.3 failed the relaxed form of the example and passed the release form, 2026-12-23"
status = { kind = "partial", by = "pack-property:loom", uncovered = "whether each pair of orderings has a model, and a run on the weakest target", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review, and it is the rule that generalises furthest beyond the queue that prompted it. x86 gives release-acquire semantics to ordinary loads and stores at no cost, so on a developer workstation an incorrect ordering produces the correct answer every time it is run -- the defect is not rare there, it is absent there, and appears in full on the first weakly-ordered deployment target."
+++

State the weakest memory model the binary will run under, and verify the ordering there, not on
the machine the code was written on.

x86 is total-store-order. Loads are not reordered with loads, and stores are not reordered with
stores. An ordinary access already carries most of what release-acquire asks for. So a missing
acquire on the consumer side of a queue, or a relaxed store where a release was needed, is not an
intermittent bug on that hardware. The processor does not reorder what the code got wrong. Every
run passes, the stress test passes, and the loop runs overnight and passes. On aarch64 (a laptop,
a cloud instance, an embedded target) the same source reorders. The queue then hands out a node
whose contents are not yet visible.

```rust
node.value.store(v, Relaxed);
ready.store(true, Relaxed);   // wrong: x86 hardware hides it, the compiler and aarch64 may reorder it

node.value.store(v, Relaxed);
ready.store(true, Release);   // pairs with the Acquire load of `ready` in pop()
```

* **Get the ordering right for the compiler as well as the processor.** There are two reorderers,
  and only one of them is the processor. A relaxed access where an acquire was needed licenses
  the *compiler* to move other accesses across it. The compiler is the same compiler on every
  target. So x86 is not a safe platform for a wrong ordering. It is a platform on which one of the
  two mechanisms cannot expose it.
* **Expect a wrong ordering on x86 to fail rarely, not never.** The hardware half of the defect is
  absent there, and the software half is not. That is why the failure on x86 is rare and confusing
  rather than impossible. The correct ordering is what makes both reorderers behave. The
  architecture only decides which one catches you.
* **Read "we have never seen it in production" as evidence about one build, not about the
  ordering.** It tells you the optimiser's mood on a particular build.
* **Treat a pass on a strongly-ordered machine as a pass on a stand-in.** The test exercised a
  stand-in whose hardware guarantees are strictly stronger than the real one's. So a pass carries little information
  about the case that matters.
* **Hold the ordering by an argument and a tool, never by a green test on one machine.** The usual
  defence against an untestable property is to run it more. Here that buys almost nothing.
  Repetition on TSO samples the same hardware guarantee every time. It varies only the compiler's
  choices, which are fixed for a given build.
* **Name the pairing at the point of use.** Every release has a named acquire that reads it, and
  the comment says which. An ordering with no partner is either a mistake or a relaxed access that
  has not admitted it.
* **Suspect every plain read of a flag that means "the pointer is ready"**, in debug and statistics code
  too. ThreadSanitizer found a missing release in crossbeam, and mimalloc repaired three such reads in
  one week, none of them on the fast path.
* **A branch does not order two reads.** "Read the index, compare it, then read the data" lets the data be read
  first on aarch64. The index needs an acquire. DPDK had this in its receive path (cd02f9c247), and the
  repair adds no instruction on x86.
* **Run the model checker or the race detector rather than the program.** Use `loom` in Rust,
  `jcstress` on the JVM, TSAN under the C++ model. These explore the orderings the hardware is
  permitted to produce, rather than the one it happened to produce.
* **Where the target is known, build and run the test suite on it.** An aarch64 CI runner is
  ordinary infrastructure now. It is the only cheap thing on this list that tests the actual
  machine.

Failure-mode check, before accepting any atomic that is not sequentially consistent: **which
architecture would show me this was wrong, and have I run it there?** If the answer is that it
passes locally, the ordering is unverified.

* `[R:verify-through-production-path]` warns about this exact shape, with the production path
  being a processor rather than a wiring channel.
* `[R:guarantee-needs-a-reader]` applies: an ordering that passes only locally is unverified,
  with the unread state being the hardware's.
