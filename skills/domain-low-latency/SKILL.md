---
name: domain-low-latency
description: "Engineering discipline for working in low-latency. Covers: attack the design in a second pass; answer the requirement at its layer; no stall inside a publication window; profiler samples where it can stop; a cpu number is not below the cpu count; a measurement matches the regime it reports; a queue without a bound has no overload behaviour; a sleeper looks again after it says it sleeps; a structure keeps the regime it was proved under; allocated is not resident; no allocation on the hot path; no coordinated omission; no false sharing on a hot line; no retry loop on a contended path; no syscall on a bounded path; transient state is not a terminal state; verify ordering on the weakest target"
---

# domain: low-latency rules

## Size a per-CPU table by the highest possible CPU number, not by the count [R:a-cpu-number-is-not-below-the-cpu-count]

> Partly held by type:cpu_slots::CpuId + lint:clippy.toml, sched_getcpu + pack-test:on-last-cpu.sh where the controls pack is installed; whether a dependency, or a pinning by worker number, takes the count for the highest number is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits bcc 7e0784d3, 8338b3a7; cilium/ebpf 9bd3c36, fbb9ed8; libbpf b85e83f; abseil f040e96b; folly 4e762598c, diffs read -- read 2026-12-23.

CPU numbers have gaps. A machine with an offline CPU has fewer CPUs than its highest number says, and a
process in a cpuset may have two CPUs with the numbers 6 and 7.

```text
virtual machine, -smp 4,maxcpus=8, then cpu1 offline:
  online 0,2-3     possible 0-7     nproc 3     CPU 3 is in use, so a table of nproc entries has no slot for it

process allowed on CPUs 6 and 7 of 12:
  sched_getcpu() 7     nproc 2     sysconf(_SC_NPROCESSORS_ONLN) 12
```

* **Size a table that is indexed by CPU with the last number in `/sys/devices/system/cpu/possible`, plus one.**
  `libbpf_num_possible_cpus()` counts them, which is the same as long as the list has no gap. The value of a
  per-CPU BPF map has one entry for each possible CPU, in order.
* **Read `possible` or `online` as a list of ranges**, such as `0,2-3`. Do not read it as a count.
* **Go over the CPUs of the set, not from 0 to the count.** `perf_event_open` on an offline CPU gives `ENODEV`.
  Skip it, and keep the CPU number with the entry.
* **Take the number of threads from `sched_getaffinity`**, not from the machine. `nproc` and
  `std::thread::available_parallelism` do. A cgroup quota is one more limit.
* **Pin a thread to a number from the allowed set.** "Worker i on CPU i" fails in a container.
* **The thread can move after you read the number.** A slot by CPU is a hint, and it needs an atomic.
* **Test in a virtual machine with a CPU offline**: `echo 0 > /sys/devices/system/cpu/cpu1/online`.

Failure-mode check: **if this process may run only on CPUs 6 and 7, which index does it use, and how long is the
array?**

Keeping two CPUs off one line is `[R:no-false-sharing-on-a-hot-line]`.

## A measurement states whether it ran warm or cold, and matches production [R:a-measurement-matches-the-regime-it-reports]

> Written for the rust and java audiences.

> Partly held by lint:BenchmarkRegime + type:measure::Measured<Warm> for a Budget<Cold> + pack-test:machine::Ready refuses where the controls pack is installed; whether the regime a benchmark states is the one production has is held by this instruction alone, and without the pack so is the whole rule.

> Written down from JMH and its samples (Aleksey Shipilev), whose existence is the standing claim that a hand-rolled microbenchmark on the JVM is wrong by default.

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

## An unbounded queue converts overload into latency instead of refusal [R:a-queue-without-a-bound-has-no-overload-behaviour]

> Written for the rust and java audiences.

> Partly held by lint:UnboundedQueue + lint:clippy.toml, unbounded constructors + type:queue::bounded where the controls pack is installed; a list used as a queue under a lock, and whether the bound is small enough is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Little's Law (J. D. C. Little, 1961): L = lambda W, so for a queue that never refuses, wait grows without bound once arrival rate exceeds service rate.

Decide what the queue does when consumption falls behind production. Growing is not a decision.

```text
L = lambda W   =>   W = L / lambda
unbounded L    =>   unbounded W
```

Queue depth is latency. That is Little's Law, not a heuristic. With arrivals at rate lambda and
mean queue length L, the mean wait is L/lambda, so an unbounded L is an unbounded wait. A queue
with no capacity limit therefore has no latency limit. Nothing holds a latency requirement stated
anywhere upstream of it.

The failure has a shape that makes it late to diagnose. Producers never block, so nothing upstream
reports a problem. Throughput looks correct, because every item is eventually processed. The only
symptom is that latency climbs monotonically. By the time it is visible, the backlog is doing work
nobody wants. Every item consumed is already stale, so capacity goes on answers to questions whose
moment has passed. That is why the system does not recover when load returns to normal. It must
drain first, at the same rate that fell behind.

* **Bound the queue, and choose the behaviour at the bound.** Four behaviours are legitimate. The
  choice is a domain decision, not a technical one.
* **Block the producer** for real backpressure. The slowest consumer sets the rate for everyone,
  and the pressure propagates to whoever can actually shed it. It is wrong where the producer must
  not be stopped, the regime `[R:no-stall-inside-a-publication-window]` is about.
* **Drop the oldest** for market data, sensor readings and telemetry. A stale tick has negative
  value, and the newest is the only one worth having.
* **Drop the newest** where the backlog is a fair queue and latecomers have not been promised
  anything.
* **Reject, and say so,** for order entry and anything whose fate a caller must know. A silently
  dropped order is worse than a refused one by the whole width of the trust the caller placed in
  the call.
* **Do not leave the choice unmade; make one of the four.** Not choosing selects a fifth behaviour
  that nobody would choose deliberately. The queue absorbs everything, degrades every item's
  latency equally, and eventually fails by exhausting memory. On a managed runtime it may fail
  instead by a collection pause the backlog itself causes. That pause slows the consumer further.
  It is the closest thing in production to a feedback loop with the wrong sign.
* **Keep a queue unbounded only where the bound genuinely lives elsewhere, and say which, in the
  code, next to the queue.** Either its producers are rate-limited upstream, or its consumer is
  provably faster than any possible arrival rate. An unbounded queue with a stated reason is a
  decision. One without a reason is the absence of a decision, wearing the same shape.

Failure-mode check: **if consumption falls behind production for ten seconds, what does this queue
do and who finds out?** If the answer is "it grows" and "nobody", there is no overload behaviour
here, only an overload symptom waiting.

## Say that you sleep, use a full fence, then look at the queue again [R:a-sleeper-looks-again-after-it-says-it-sleeps]

> Partly held by type:wake::Sleeper::wait + pack-property:loom, no fence where the controls pack is installed; whether a sleep written by hand, or one with an io_uring thread, has a model, and each producer calls the wake is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits seastar 788c46cb; glommio 68552c2; liburing 744f415; tokio 7c8b8877, diffs read; scx ef5e1c2f, message read -- read 2026-12-23.

A producer skips the costly wake when nobody sleeps. That is two threads who each write one variable and read
the other's. Without a full fence each may miss the other's write, and x86 does this too.

```rust
// the consumer, before it sleeps           // the producer
asleep.store(true, Relaxed);                work.store(true, Release);
fence(SeqCst);                              fence(SeqCst);
if work.load(Acquire) { return run(); }     if asleep.load(Relaxed) { wake(); }
park();
```

```text
                                            loom 0.7.3          x86, 300000 rounds
store Release, load Acquire, no fence       finds lost wake     both missed each other in 46
the fence, but no second look at the work   finds lost wake     not run
the fence and the second look               passes              0
```

* **Put a `SeqCst` fence between the store and the load on both sides.** Release and acquire do not order a
  store before a later load.
* **Keep `Release` and `Acquire` on the work as well.** The fence settles who sees whom, not the item behind the
  flag. With `Relaxed` on both, loom reported a concurrent read and write of the item.
* **Use a wake that is remembered**: `unpark`, a semaphore, an eventfd. It can come after the second look and
  before the park. A `notify_one` without the lock is lost there, and loom found the hang.
* **Look at the work again after the flag is set.** The first look is only for speed.
* **Clear the flag when you wake, and look once more.** scx had lost work after that step.
* **For a ring with `IORING_SETUP_SQPOLL` the kernel thread is the sleeper.** Put a full fence after the tail
  store and before you read `NEED_WAKEUP`. liburing had missed it.
* **Do not just remove the fence because it is slow.** Remove the sleep: busy-poll where the deadline asks for
  it. Or let the sleeper call `membarrier`, as glommio does, and the producer needs only a compiler fence.
* **Prove it in loom with a fence, not with `SeqCst` on the accesses.** loom does not model those fully.
* **A timeout in the park hides this.** The item is only late. Count the parks that end by timeout with work
  waiting.

Failure-mode check: **if both sides run at the same moment, which fence makes one of them see the other?**

Why a green test does not settle this is `[R:verify-ordering-on-the-weakest-target]`. What the wake costs is
`[R:transient-state-is-not-a-terminal-state]`. The same lost wakeup under a lock is
`[R:a-wakeup-finds-only-those-who-sleep]`.

## A structure is correct only under the concurrency regime its proof assumed [R:a-structure-keeps-the-regime-it-was-proved-under]

> Written for the rust and java audiences.

> Partly held by type:SingleOwner + lint:RawSingleSidedQueue + type:mpsc::Consumer, not Clone + type:mpsc::Consumer, not Sync where the controls pack is installed; any structure that is not wrapped, such as a HashMap that two threads use is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores -- where the regime is stated in the algorithm's name and nowhere in its code.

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

## Memory that has never been touched is not yet memory [R:allocated-is-not-resident]

> Written for the rust and java audiences.

> Partly held by pack-test:HotJvm.require + pack-test:usage::Resident, assert_resident where the controls pack is installed; memory outside the Java heap is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Ulrich Drepper, "What Every Programmer Should Know About Memory" (2007), on demand paging and the cost of a first touch.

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

## Answer a requirement at the layer it lives at [R:answer-the-requirement-at-its-layer]

> Written for the rust and java audiences.

A requirement about the machine is not answered by picking a faster crate, a better-reputed
transport, or an asynchronous API. Those are library-level decisions. They may be correct, and
they may even help. But they do not *hold* a systems-level constraint. Treating them as though
they do converts an open question into a closed one with nothing behind it.

```text
Requirement:  do not fault a page on the send path
Not held by:  a faster crate, a better-reputed transport, an asynchronous API
Held by:      a pre-faulted and locked mapping
```

* **Before choosing anything, state which layer the requirement lives at, and satisfy it there.**
  Requirements about the machine include: do not perturb a neighbouring isolated core, do not
  fault a page on the send path, do not take a lock a real-time thread contends for.
* **Name what holds the requirement at that layer**: a CPU affinity mask, an isolated core list,
  a memory policy, a pre-faulted and locked mapping, a thread priority, a cgroup. If the answer to
  "what holds this?" is the name of a library, the requirement is unheld.
* **Leave a requirement open rather than close it at a layer that cannot keep it.** The failure is
  not the wrong choice; it is the wrong ledger entry. A constraint marked satisfied stops being
  examined. An open constraint is still visible to the next person. So leaving it open is
  strictly better.
* **Then run the second pass.** `[R:attack-the-design-in-a-second-pass]` exists because the
  person who chose the mechanism is the last person able to see that they answered at the wrong
  layer.

Failure-mode check: **what holds this requirement, and is the answer the name of a library?**

Two rules meet here, and neither subsumes this one:

* `[R:measure-cost-per-task]` governs *how to choose* a mechanism: by what it actually costs and
  touches, never by reputation. Its failure-mode check asks under what configuration the mechanism
  causes the exact harm it was chosen to prevent. That check is necessary and not sufficient: a
  mechanism can pass it and still be the wrong layer to have asked at.
* `[R:guarantee-needs-a-reader]` is the general form of the ledger failure: a claim with nothing
  reading the state it asserts. This rule is the shape that claim takes when the state is a
  property of the machine rather than of the code.

## Attack the design in a separate pass, and build nothing in it [R:attack-the-design-in-a-second-pass]

> Written for the rust and java audiences.

> Has recurred 1 time(s) since it was written; most recently 2026-09-14.

The pass that produced a design cannot review it. It carries every assumption that went into the
design, including the ones nobody stated. It reads the output as confirmation, because
confirmation is what it was optimising for. A review folded into the build is not a weak review.
It is the build, wearing a different label.

```text
Evidence:  the install command exited zero and printed nothing
Read as:   a successful install
Opposite:  the old binary was already there, and nothing was rebuilt
```

* **When a component is finished, do a second pass whose only job is to attack it.** Build
  nothing in that pass. Separate it from the build in time and in intent, and give it the four
  jobs below.
* **Justify the choice against the simpler alternative that was not taken.** Ask "why not the
  obvious thing", not "is this good". If the obvious thing was never considered, that is the
  finding.
* **Walk the failure modes out loud.** Under what configuration does this do the thing it was
  chosen to prevent? What does it do under saturation, on a cold cache, on the first message
  after an idle period, and when the peer is slow rather than absent?
* **Prove the stated constraint; do not restate it.** "It does not perturb the isolated cores" is
  a claim. The affinity mask, the thread inventory and the measurement are the proof.
  `[R:answer-the-requirement-at-its-layer]` is what this pass is usually checking.
* **Ask what the evidence would look like if the opposite were true.** An artefact that exists, a
  command that exited zero and a test that passed are all compatible with the work never having
  happened. That is `[R:verdict-survives-the-channel]`, and it is the single most common thing
  this pass catches.
* **Make the pass mandatory for anything latency-sensitive.** There the failure does not announce
  itself. A design that perturbs a neighbouring core, allocates on a send path, or faults a page
  under load still passes every functional test. The cost appears as unexplained tail latency
  somewhere else entirely. Somebody who was not there meets it days later, and can attribute it
  to nothing.

Failure-mode check: **did a separate pass that built nothing walk the failure modes, justify the
choice against the simpler alternative, and ask what the evidence would show if the opposite were
true?**

## A latency-bounded path does not enter the allocator [R:no-allocation-on-the-hot-path]

> Written for the rust and java audiences.

> Partly held by lint:HotPathAllocates + lint:HotPathLeaves + pack-test:Allocation + pack-test:alloc_count::Counting + compiler:a no_std crate without alloc where the controls pack is installed; a hot path that nobody marked @HotPath is held by this instruction alone, and without the pack so is the whole rule.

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

## A load generator that waits for the system deletes the system's worst latencies [R:no-coordinated-omission]

> Written for the rust and java audiences.

> Partly held by type:OpenLoop + lint:RawHistogram + type:open_loop::Due + lint:clippy.toml, Instant::elapsed where the controls pack is installed; a load generator outside this code, and samples kept without HdrHistogram is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Gil Tene, "How NOT to Measure Latency"; and HdrHistogram's recordValueWithExpectedInterval, which exists to correct it.

A closed-loop generator sends a request, waits for the response, then sends the next. It is the
natural way to write one, and it measures the wrong thing. When the system under test stalls, the
generator stalls with it. The figure it reports is then not a percentile of the system's
behaviour.

```text
Intended rate: one request every 10ms.   The system stalls for one second.
Closed loop:   issues one request in that second, records one sample of 1000ms.
Open loop, or a real user population:  issues a hundred.
               The first waits 1000ms, the next 990ms, the next 980ms, down to the last.
               The stall's true contribution: a hundred samples averaging about 500ms.
```

The error is neither small nor noisy. Ninety-nine of the hundred worst samples were never taken,
so they cannot appear at any percentile. The tail is the only part of the distribution anyone
asked about. It is computed over a sample set with the bad events systematically removed. That
is how "the 99.9th percentile is 2ms" and "the 99.9th percentile is 800ms" can both be
measurements of the same system on the same afternoon.

Three properties make it worse than ordinary measurement error. They are why it needs a rule, not
care:

* **It is systematic, not random.** Running longer, repeating the experiment, or averaging across
  runs does not reduce it. Every run omits the same events for the same reason.
* **It always flatters.** The bias has one direction. A number that is wrong in an unknown
  direction invites suspicion; a number that is always optimistic gets believed.
* **It scales with the badness it hides.** The worse the stall, the more samples the generator
  fails to take. So the measurement degrades fastest exactly where the system does.

The actions:

* **Before reporting any latency figure, ask: when the system under test stalls, does my load
  generator stall with it?** If it does, the figure is not a percentile of the system's
  behaviour.
* **Drive load open-loop, at a stated rate.**
* **Record each request's latency from the time it was due to be sent**, not from the time the
  generator got round to sending it.
* **Where a closed-loop harness cannot be replaced, correct the recording.**
  `recordValueWithExpectedInterval` exists for precisely this. It is not an optional refinement.
* **Report the intended rate beside the percentile.** A tail latency with no load attached to it
  is not a measurement of anything. `[R:no-retry-loop-on-a-contended-path]` makes the same point
  about producer counts.

Failure-mode check: **what stops my instrument from taking a sample, and would it stop at the
moments I care about?**

`[R:measure-the-claim-not-a-subset]` is the near neighbour, and the two are deliberately separate.
There, an analyst measures a narrower set than the claim covers and manufactures a discrepancy;
the remedy is to state the scope. Here the instrument silently deletes samples while the analyst
does everything right. The scope looks identical, and the remedy is in the harness, not in the
reasoning. Both are one family, a subset wearing the whole, with a different mechanism and a
different fix.

## Two hot values on one cache line contend without sharing anything [R:no-false-sharing-on-a-hot-line]

> Written for the rust and java audiences.

> Partly held by compiler:lines::separate_lines! where the controls pack is installed; whether the fields named are all the fields that different cores write is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Ulrich Drepper, "What Every Programmer Should Know About Memory" (2007), §3.3 on cache coherency and §6.4 on multi-threaded optimisation; extended from commits disruptor bd5d7d8; tokio 5260a867, 38d1bcd9; aeron 5199e94d3, read 2026-12-23; extended from commits dpdk 1aa79b747b, a7ba9d0489, 0b765b4335; crossbeam 0f81a69, 4bb27db; ovs 15ba075d3, read 2026-12-23; measured with rustc 1.100.1 on a Ryzen 9 5950X, 2026-12-23.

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

## A contended path completes in a fixed number of steps, or its worst case is unbounded [R:no-retry-loop-on-a-contended-path]

> Written for the rust and java audiences.

> Partly held by lint:HotPathRetries + lint:clippy.toml, compare_exchange where the controls pack is installed; a contended path that nobody marked @HotPath is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores); corrected 2026-12-23 on JDK 25, from a run of both pushes at 1 to 16 threads on x86.

On a path many writers contend for, prefer a structure whose writer side is a single
unconditional atomic operation over one that retries until it wins.

```rust
// Vyukov MPSC push: one exchange, which cannot fail.
let prev = self.head.swap(node, AcqRel);  // attempts: one, with 1 producer or 60
(*prev).next.store(node, Release);        // then the back-link

// Treiber push: compare-and-swap until this writer wins.
loop {
    let head = self.head.load(Acquire);
    (*node).next = head;
    if self.head.compare_exchange(head, node, Release, Relaxed).is_ok() {
        break;                            // attempts: no bound the code can state
    }
}
```

* **Make the writer side one unconditional atomic operation.** The Vyukov MPSC enqueue swaps the
  new node into the head with one atomic exchange, then stores the back-link. The exchange cannot
  fail, so it cannot be retried. The number of attempts is one, whether one producer is pushing
  or sixty.
* **Treat that as a bound on steps, not on time.** That difference is the whole of what this rule
  does and does not promise. Under contention, an exchange still has to take the cache line
  exclusively. The line can be in only one core's cache at a time, so sixty producers hammering
  it queue for it. The *time* for one enqueue grows with the number of contenders, even though
  the *step count* does not.
* **Choose the exchange because its worst case is a queue you can reason about, not because it is
  free.** Wait-freedom buys two things: the growth is linear, and every attempt makes progress. A
  retry loop has no such floor, and an unlucky writer can lose repeatedly. More contenders both
  lengthen each round and make losing more likely. So the tail grows faster than linearly, and
  has no bound the code can state.
* **Justify a Treiber-style CAS loop before using it.** It reads the head, builds the node,
  compares-and-swaps, and goes round again if somebody else got there first. Every individual
  operation is cheap. The structure is lock-free by the textbook definition, which guarantees
  that *the system* makes progress. It guarantees nothing whatever about *this writer*, which may
  lose arbitrarily many times.
* **Read lock-freedom as a property of the ensemble, and latency as a property of the
  individual.** Lock-freedom is a liveness property of the ensemble. The two are routinely
  confused, because the word "free" is doing work it was never asked to do.
* **Read the progress guarantee per role, never for the structure as a whole.** Vyukov's own
  summary is "wait-free and fast producers", and it is exact about producers. The consumer of the
  same queue is **obstruction-free**: a producer descheduled mid-push can hold it up. That is the
  algorithm's listed disadvantage, not a subtlety of it. A structure described by the guarantee of
  its best-served role gets adopted for the role it serves worst.
* **Report every producer-side latency with the producer count it was taken at.** This
  measurement trap is what makes this a rule rather than a preference. At two producers a retry loop's mean
  looks fine, because most attempts succeed first time. The tail moves first and moves faster, and then the
  mean goes too. Pushing without a pause on JDK 25 took 1.1 attempts at 2 threads, 2.3 at 8 and 5.1 at 16,
  with a worst case of 113. The mean was then 7 times that of the exchange, and the 99th percentile 20
  times. A benchmark at two producers and a production deployment at
  thirty-two are not the same experiment. A load test at a low producer count cannot see it.

Failure-mode check, before adopting any lock-free structure on a contended path: **how many times
can one writer go round before it succeeds, and what bounds that number?** If the answer is "in
practice, not many", the path is unbounded and nothing holds it.

* `[R:measure-cost-per-task]` is the general form: choose by what a mechanism actually costs,
  never by its reputation. "Lock-free" is exactly the kind of reputation it warns about.
* `[R:answer-the-requirement-at-its-layer]` is the sibling that catches the other half. A bounded
  producer path is a property of the algorithm. It does not survive being wrapped in something
  that allocates or takes a lock.

## A writer that can be stopped mid-publication makes the reader's latency the scheduler's [R:no-stall-inside-a-publication-window]

> Written for the rust and java audiences.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores).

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

## A syscall on a bounded path hands the deadline to the kernel [R:no-syscall-on-a-bounded-path]

> Written for the rust and java audiences.

> Partly held by lint:HotPathLeaves + pack-test:syscalls::assert_no_syscalls where the controls pack is installed; a path that nobody marked @HotPath, and a page fault is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux seccomp(2) and vdso(7); a filter run on kernel 6.6.114 with the TSC clocksource -- run 2026-12-23, for what was added that day.

Which calls on a path enter the kernel cannot be read from the source. Nothing about the
spelling distinguishes a syscall from a function call.

A mode switch is the floor, not the cost. On top of it sits whatever the kernel does inside the
call, plus what it evicts: the return comes back to a cache and TLB partly filled with kernel
working set. The floor itself moved within living memory. The Spectre and Meltdown mitigations
(page-table isolation, indirect-branch controls) multiplied the entry and exit cost several
times over. A great deal of latency-sensitive code was measured and written in a world that no
longer exists, and has never been re-measured in this one.

```c
clock_gettime(CLOCK_MONOTONIC, &ts);  // clocksource TSC: vDSO, no syscall
                                      // HPET or acpi_pm: the same call traps
```

* **Know which calls on the path enter the kernel.** The calls that reach it without announcing
  it are the ones to look for, and the bullets below name them.
* **Read the clocksource on the actual machine, rather than assuming it.** `clock_gettime` is
  served from the vDSO, with no syscall, in tens of nanoseconds, only while the clocksource is
  TSC. With the clocksource at HPET or `acpi_pm`, the same call traps, and costs a microsecond or
  more. Read `/sys/devices/system/clocksource/*/current_clocksource`. A timestamp taken per
  message is the commonest way this lands on a hot path.
* **Let a seccomp filter find the calls in a test.** After the warm-up, install a filter on the thread that
  allows only `exit` and kills the process for anything else. Then run the path. The filter must test `arch`
  first. It must kill, and not return an error: with `SECCOMP_RET_ERRNO` a `write` failed and nobody saw it.

  ```text
  passed   arithmetic, clock_gettime(CLOCK_MONOTONIC) with the TSC, an uncontended mutex, malloc(64)
  killed   clock_gettime(CLOCK_THREAD_CPUTIME_ID), malloc(1 MB), write
  ```

  It sees only the branches that ran, and it does not see a page fault.
* **Take the timestamp once and pass it.**
* **Format and hand off a log line; never write from the path.** A log call that formats and
  writes is a write syscall. It blocks if the sink is a pipe or a full buffer. Batch and defer
  logging to another thread.
* **Pre-allocate and pre-fault.** The allocator's fast path is userspace; its slow path is `mmap`
  or `brk`. This is the kernel-side half of `[R:no-allocation-on-the-hot-path]`.
  `[R:allocated-is-not-resident]` is the same trap, reached without any call at all: a page fault
  is a trap into the kernel that no audit of call sites will find.
* **Keep locks uncontended, or remove them.** An uncontended futex-based mutex stays in
  userspace; a contended one enters the kernel to sleep. So the lock's cost is a function of the
  contention, which is a function of load. That is why it is absent from every unloaded
  measurement.
* **Use kernel bypass or busy-polling where the I/O itself is the bound.** Every socket send and
  receive enters the kernel, unless the path is kernel bypass or busy-poll.
* **Move the work off the path, rather than making it cheaper.** The remedies are per-call, and
  that is what most of them mean.

Failure-mode check: **which of the calls on this path enters the kernel, and what did I read to
know that?** If the answer is that it looks like a library call, nothing has been established.
The clock is the one that will be wrong.

## A sampling profiler reports where it was allowed to stop, not where the time went [R:profiler-samples-where-it-can-stop]

> Written for the rust and java audiences.

> Written down from The Java safepoint-bias literature (Nitsan Wakart, Psy-Lob-Saw); async-profiler's rationale for AsyncGetCallTrace over JVMTI stack walks; corrected 2026-12-23 on JDK 25, from a run of one counted loop under four collectors.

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

## A window between two stores is not a state the reader may act on [R:transient-state-is-not-a-terminal-state]

> Written for the rust and java audiences.

> Partly held by type:PollState + type:mpsc::Pop, an exhaustive match + lint:clippy::wildcard_enum_match_arm where the controls pack is installed; a queue of your own that still answers null for both states is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores; and grivet/mpsc-queue, a C11 implementation whose poll() splits the window out as MPSC_QUEUE_RETRY.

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

## Memory ordering is verified on the weakest architecture it ships to [R:verify-ordering-on-the-weakest-target]

> Written for the rust and java audiences.

> Partly held by pack-property:loom where the controls pack is installed; whether each pair of orderings has a model, and a run on the weakest target is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits crossbeam b66094e; mimalloc 5c2ca7d2, 98d2fcea, 1d7e5875; tokio d4fb4bb9 -- read 2026-12-23, for what was added that day; extended from commits dpdk cd02f9c247; tokio-uring 13f7409, read 2026-12-23; loom 0.7.3 failed the relaxed form of the example and passed the release form, 2026-12-23.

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

<!-- relearn:generated v0.9.0 sha256=6481f0fa1348f80951d4219b34c6a151b6d897f1278c85d7ef914e50df95f20b rules=R:a-cpu-number-is-not-below-the-cpu-count,R:a-measurement-matches-the-regime-it-reports,R:a-queue-without-a-bound-has-no-overload-behaviour,R:a-sleeper-looks-again-after-it-says-it-sleeps,R:a-structure-keeps-the-regime-it-was-proved-under,R:allocated-is-not-resident,R:answer-the-requirement-at-its-layer,R:attack-the-design-in-a-second-pass,R:no-allocation-on-the-hot-path,R:no-coordinated-omission,R:no-false-sharing-on-a-hot-line,R:no-retry-loop-on-a-contended-path,R:no-stall-inside-a-publication-window,R:no-syscall-on-a-bounded-path,R:profiler-samples-where-it-can-stop,R:transient-state-is-not-a-terminal-state,R:verify-ordering-on-the-weakest-target -- DO NOT EDIT; regenerate with `relearn build` -->
