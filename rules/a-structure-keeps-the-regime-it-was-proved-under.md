+++
tag = "R:a-structure-keeps-the-regime-it-was-proved-under"
title = "A structure is correct only under the concurrency regime its proof assumed"
error_class = "Using a data structure outside the concurrency regime its correctness argument assumed, so it silently duplicates, loses or corrupts data in a race that interleaves only under load"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores -- where the regime is stated in the algorithm's name and nowhere in its code"
status = { kind = "partial", by = "type:SingleOwner + lint:RawSingleSidedQueue + type:mpsc::Consumer, not Clone + type:mpsc::Consumer, not Sync", uncovered = "any structure that is not wrapped, such as a HashMap that two threads use", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review. The prompt was noticing that the regime of the queue under discussion is carried entirely by four letters in its name: MPSC states the precondition, the implementation contains nothing that enforces it, and a second consumer compiles, links, runs and is wrong."
+++

MPSC means multi-producer, **single**-consumer, and the single is a precondition rather than a
description. Vyukov's `mpscq_pop` reads `self->tail`, walks from it, and writes it back. That is
a plain load and a plain store, unsynchronised, because exactly one thread was assumed to be
executing them. Two consumers interleave there. Both can return the same node, or one can lose a
node entirely. Neither outcome raises anything: there is no assertion, no lock to contend and no
error path. The queue returns plausible values, and the program continues with a duplicated or
vanished item.

```rust
// The regime in the type: the queue hands out exactly one consumer handle.
pub fn mpsc<T>() -> (Producer<T>, Consumer<T>) { todo!() }

impl<T> Consumer<T> {                       // Consumer is neither Clone nor Sync
    pub fn pop(&mut self) -> Option<T> {    // &mut self: the borrow checker
        todo!()                             // enforces one caller at a time
    }
}
```

* **Read the regime out of the structure's correctness argument, then name what in the code
  prevents violating it.** "The documentation says single-consumer" is not a mechanism.
* **Expect a violation to stay silent, and to wait for load.** That silence is the whole problem,
  and load compounds it. Two consumers running a hundred operations may never interleave in the
  window that matters. The test suite passes, the staging soak passes, and the interleaving
  arrives with production traffic. From the outside, a defect that appears only under conditions
  you cannot reproduce is indistinguishable from a defect somewhere else entirely.
* **Put the regime in the type, where the language allows it.** Hand out exactly one consumer
  handle at construction. Make it neither `Clone` nor `Sync`. Take `&mut self` on `pop`, so the
  borrow checker enforces exclusivity. Then "two consumers" is not a bug to find but a program
  that does not compile. This is `[R:make-illegal-states-unrepresentable]`, and
  `[R:typestate-for-protocols]` where the regime changes across a structure's lifetime.
  It is the highest-leverage instance of that discipline in the whole domain. The alternative control is a sentence in a
  header comment, and the failure it prevents is unattributable.
* **Where the language will not carry the regime, make the control something that runs.** Java
  has no such handle. In a debug build, record the owning thread on first use and assert it on
  every later call. Or route all consumption through a single object whose construction is the
  only place the invariant is stated. A comment is not a control
  (`[R:guarantee-needs-a-reader]`).
* **Check the whole class, not only queues.** The other members fail the same way:
  * an SPSC ring with two producers;
  * a structure documented as not reentrant, entered from a signal handler or a callback;
  * a `HashMap` reached from two threads, because the field that held it became shared three
    refactorings later;
  * an iterator held across a mutation.

  In each case the regime was a hypothesis of the correctness argument, and nothing in the
  artefact records it.

Failure-mode check: **what regime does this structure's correctness argument assume, and what
would fail if I violated it right now?** If the honest answer is "the name says so" or "we are
careful", the structure is unguarded. The next person to reach for it will not know.
