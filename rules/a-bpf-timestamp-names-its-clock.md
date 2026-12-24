+++
tag = "R:a-bpf-timestamp-names-its-clock"
title = "A BPF timestamp is converted with the clock that made it"
error_class = "Turning bpf_ktime_get_ns into wall time by adding the boot time, although that clock stops while the machine sleeps, so every event after a suspend is dated too early"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-23"
origin = "codified"
source = "Commits opentelemetry-ebpf-profiler f6c6dbd; falcosecurity/libs 941b051e; bpftrace e0a7b05f; tetragon 89fee27bc, diffs read; falcosecurity/libs d66ddf9a, tetragon 5f637de6d and tracee f5cb740e, messages read -- read 2026-12-23"
status = { kind = "partial", by = "type:bpf_clock.h in the program + lint:mono_stamp_out.cocci", uncovered = "whether a stamp that a map carries, or a loader outside C reads, is converted with its own clock", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Four tracing tools had dated events with a monotonic stamp and the boot time. Virtual machines on kernels 5.10, 6.1 and 7.0 were suspended for 8 seconds and showed an error of about 7 seconds."
+++

`bpf_ktime_get_ns` is CLOCK_MONOTONIC, which stops while the machine sleeps. `bpf_ktime_get_boot_ns` is
CLOCK_BOOTTIME, which does not. The two agree on a server that never sleeps, so the mistake passes its tests.

```text
a virtual machine, an 8 s suspend, the BPF stamp added to the boot time:
kernel   ktime_get_ns   ktime_get_boot_ns   event dated with ktime_get_ns   with ktime_get_boot_ns
5.10         3.2 s            10.7 s               7.4 s too early                 0.0 s
6.1          4.0 s            11.8 s               7.8 s too early                 0.0 s
7.0          3.4 s            10.9 s               7.6 s too early                 0.0 s
```

* **Use `bpf_ktime_get_boot_ns` for a stamp that will become wall time**, or that is compared with the start
  time in `/proc/PID/stat` or with `start_boottime`. The field `start_time` of a task is monotonic. The kernel
  has the helper from 5.8.
* **Convert with the same clock in user space.** The offset is `CLOCK_REALTIME - CLOCK_BOOTTIME`, both read
  with `clock_gettime`. For a monotonic stamp it is `CLOCK_REALTIME - CLOCK_MONOTONIC`.
* **Take the offset again from time to time.** NTP moves CLOCK_REALTIME, and a suspend holds CLOCK_MONOTONIC
  back.
* **Do not take the boot time from `btime` in `/proc/stat`.** It has whole seconds only. Falco replaced it.
* **Use `bpf_ktime_get_ns` for a duration**, when sleep should not count.
* **Use one clock in all programs of one tool.** In Tetragon, programs on one host disagreed.
* **Put the clock in the field name**: `boot_ns`, `mono_ns`. A bare `ts` lets the reader guess.

Failure-mode check: **if the machine slept for an hour before this event, what time would the report show?**

A map or record shared by two programs is `[R:a-bpf-record-is-defined-once]`.
