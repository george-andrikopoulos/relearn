+++
tag = "R:no-syscall-on-a-bounded-path"
title = "A syscall on a bounded path hands the deadline to the kernel"
error_class = "Making a system call on a latency-bounded path, so its worst case includes a mode switch, the kernel's work and a partly evicted cache and TLB"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-18"
origin = "codified"
source = "Linux seccomp(2) and vdso(7); a filter run on kernel 6.6.114 with the TSC clocksource -- run 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:HotPathLeaves + pack-test:syscalls::assert_no_syscalls", uncovered = "a path that nobody marked @HotPath, and a page fault", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-09-18 from the same review. The reason it is worth a rule rather than general knowledge is the clock: `clock_gettime` is a vDSO call costing tens of nanoseconds on one machine and a genuine syscall costing a microsecond on another, decided by a sysfs setting nobody in the code path has read, and the call looks identical in both."
+++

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
