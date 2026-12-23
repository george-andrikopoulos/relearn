+++
tag = "R:a-per-cpu-buffer-has-one-user-at-a-time"
title = "A per-CPU map keeps other CPUs out, and does not keep out another program on the same CPU"
error_class = "Building a record in a per-CPU scratch buffer, or adding to a per-CPU counter, as if nothing else could run on that CPU until the program ends, so that a second program that preempts or interrupts the first overwrites the record or loses the update"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-23"
origin = "codified"
source = "Commits falcosecurity/libs 4bbd7852, a3b62311, c8036ab2; tetragon 75469da95, 3653256d4; tracee 35bd8c1b; opentelemetry-ebpf-profiler 83655bb; kernel/trace/bpf_trace.c in the 7.0 source -- read 2026-12-23. Reproduced the same day in virtual machines on kernels 6.1, 6.6, 6.12 and 7.0.0-56 with clang 21.1.8"
status = { kind = "partial", by = "pack-detector:load-matrix.sh", uncovered = "whether two programs that share a per-CPU map can interrupt each other", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Falco, Tetragon, Tracee and the OpenTelemetry profiler had each built events in one per-CPU buffer and sent records made of two events. Falco's commit names the kernels that widened the window: syscall tracepoints can be preempted since 6.13 and ordinary tracepoints since 7.0. The 7.0 source read here still turns preemption off around BPF programs on syscall tracepoints, and the test agrees."
+++

A program too big for its 512-byte stack builds its event in a per-CPU map. That is safe from the other
CPUs. A task switch or an interrupt can still start another program on this CPU, and it gets the same slot.

```c
struct buf *b = bpf_map_lookup_elem(&scratch, &zero);   /* PERCPU_ARRAY, shared by two programs */
b->tid = tid;
/* ... a long build; another program may run here ... */
if (b->tid != tid)                                      /* it did: the record is now a mixture */
        __sync_fetch_and_add(&torn, 1);
```

```text
two fentry programs, four threads on one CPU, a build made long on purpose, kernel 7.0.0-56:
default (lazy) preemption   10005 runs     41 records overwritten   1265 per-CPU increments lost
preempt=full                 6682 runs    455 records overwritten   3272 per-CPU increments lost
the same with one program: 0 overwritten, but 100405 runs skipped by the kernel's recursion guard
```

* **Give each program its own scratch map**, unless its hooks run with preemption off and no interrupt
  uses the buffer. fentry, fexit, tp_btf and LSM
  programs stop only migration to another CPU. In the same test two
  kprobes and two syscall raw tracepoints did not collide.
* **Claim the buffer, and test the claim before you send.** Write an owner id first. If it changed, drop the
  record and count it (`[R:a-dropped-event-is-counted]`). Falco does this.
* **Take a free slot from a small pool, or key a hash map by thread, CPU and interrupt level**, when a
  dropped event is not acceptable. The thread id alone is not enough: every idle task has pid 0.
* **Claim with one atomic instruction.** A read followed by a write lets two programs take one slot. An atomic
  that returns the old value needs kernel 5.12; 5.10 refused to load it.
* **Use `__sync_fetch_and_add` on a per-CPU counter too**, if two programs or an interrupt add to it.
* **Read `recursion_misses` in `bpftool prog show`.** The kernel does not start a tracing program that is
  already running on this CPU. That event is lost, and no counter of yours sees it.

Failure-mode check: **if this program stops half way and another one runs on this CPU, which bytes of its
record are still its own?**

A counter shared between CPUs is `[R:a-shared-bpf-counter-is-per-cpu-or-atomic]`.
