+++
tag = "R:a-cpu-number-is-not-below-the-cpu-count"
title = "Size a per-CPU table by the highest possible CPU number, not by the count"
error_class = "Sizing an array by the number of online or allowed CPUs and indexing it by the current CPU number, so with an offline CPU, a hotplug slot or a cpuset the index is past the end"
home = { kind = "domain", name = "low-latency" }
created = "2026-12-23"
origin = "codified"
source = "Commits bcc 7e0784d3, 8338b3a7; cilium/ebpf 9bd3c36, fbb9ed8; libbpf b85e83f; abseil f040e96b; folly 4e762598c, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "type:cpu_slots::CpuId + lint:clippy.toml, sched_getcpu + pack-test:on-last-cpu.sh", uncovered = "whether a dependency, or a pinning by worker number, takes the count for the highest number", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. bcc, cilium/ebpf, libbpf, abseil and folly had each assumed that CPU numbers have no gaps. The numbers come from a virtual machine with hotplug slots and from a process with two allowed CPUs."
+++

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
