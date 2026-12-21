+++
tag = "R:a-shared-bpf-counter-is-per-cpu-or-atomic"
title = "A counter that every CPU writes is per-CPU, or updated atomically"
error_class = "Incrementing a value in a shared array or hash map with a plain `+= 1`, so that when the program runs on several CPUs at once increments are lost and the count reads low"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, BPF > BPF_MAP_TYPE_ARRAY and BPF_MAP_TYPE_PERCPU_ARRAY, Usage > Concurrency and Examples > Userspace -- read 2026-12-21. The CPU masks were read on this machine; nothing was loaded"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. The kernel documentation says a value updated in place in an array map must use primitives like __sync_fetch_and_add, and sizes the per-CPU read with libbpf_num_possible_cpus(). On this WSL2 VM, /sys/devices/system/cpu/possible and online are both 0-11, so a test here cannot tell the two counts apart."
+++

The same program runs on every CPU at once. A shared map value is one memory location, and `*n +=
1` is a load and a store, so two CPUs that interleave lose an increment.

```c
__u64 *n = bpf_map_lookup_elem(&counts, &key);  /* ARRAY: one slot for all CPUs */
if (n)
        *n += 1;                                /* loses increments under load */
if (n)
        __sync_fetch_and_add(n, 1);             /* exact, but one contended line */
/* PERCPU_ARRAY: one slot per CPU, summed in user space */
```

* **Count hot events in a per-CPU map.** Each CPU writes its own slot, so there is no lost update
  and no line bouncing between cores.
* **Use `__sync_fetch_and_add` for a shared value** that must stay a single number. Every CPU
  then contends for that one cache line.
* **Read a per-CPU value with a buffer for every possible CPU, not every online one.** Size it
  with `libbpf_num_possible_cpus()`. Each element is aligned to 8 bytes.
* **Test on a host where `possible` and `online` differ**, such as a VM with hotplug slots. Where
  they match, a buffer sized by online CPUs passes the test.
* **Sum the slots in user space, and read the sum as approximate.** The slots are not read at one
  instant.

Failure-mode check: **how many CPUs can run this program at the same moment, and what happens to an
increment when two of them do?**

The cost of the atomic choice is `[R:no-false-sharing-on-a-hot-line]`.
