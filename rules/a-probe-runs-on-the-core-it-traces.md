+++
tag = "R:a-probe-runs-on-the-core-it-traces"
title = "A tracing program runs on the core where its event fires, so an isolated core pays for it"
error_class = "Attaching a probe to a hot kernel path on a host with isolated cores, believing tracing is free, so that the probe and its wakeups run on the latency-critical core inside the thread it traces"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel include/linux/filter.h at master (__bpf_prog_run: two sched_clock() reads per run while bpf_stats_enabled is set); kernel/bpf/ringbuf.c at master (bpf_ringbuf_commit queues irq_work unless BPF_RB_NO_WAKEUP); Linux kernel documentation, Trace > Kernel Probes (Kprobes) -- read 2026-12-21. The sysctl was read on this machine; nothing was attached or measured"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. A kprobe, fentry or tracepoint program runs synchronously in the context that hit the event. A ring buffer commit that finds the consumer waiting queues irq_work on the committing CPU, which is an interrupt on a nohz_full core. kernel.bpf_stats_enabled reads 0 on this WSL2 VM, so no run-time cost is recorded until someone turns it on."
+++

A tracing program is not a separate observer. It runs on the CPU where the event fired, inside the
thread that fired it, before that thread continues. A probe on a syscall that a latency-critical thread
makes runs on that thread's isolated core.

```sh
# not run here: needs root. Measure only for a window; stats cost two clock reads a run
sysctl -w kernel.bpf_stats_enabled=1
bpftool prog show id 42          # run_time_ns and run_cnt: the mean cost per event
sysctl -w kernel.bpf_stats_enabled=0
```

* **List the cores each program can run on**, from the events it attaches to. A probe on a
  syscall or a scheduler event runs on every core that makes it.
* **Filter first.** Test the CPU or the process against a `const volatile` value at the top of the
  program, before any map lookup, so an untraced core pays a compare and a return.
* **Submit from an isolated core with `BPF_RB_NO_WAKEUP`**, and poll the ring buffer from a
  housekeeping core. The default wakeup raises irq_work on the core that submitted.
* **Measure the cost on the production kernel, under load, with stats on for the window only.**
  The measurement adds its own cost.
* **Prefer fentry to kprobe on a hot function.** A kprobe that cannot use ftrace traps through a
  breakpoint on every hit.

Failure-mode check: **which core runs this program when its event fires, and is that a core whose
latency you are paid to protect?**

The requirement lives at the system layer: `[R:answer-the-requirement-at-its-layer]`. The
measurement matches the regime: `[R:a-measurement-matches-the-regime-it-reports]`. A syscall on the
path is already `[R:no-syscall-on-a-bounded-path]`. A probe makes it cost more.
