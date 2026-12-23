+++
tag = "R:a-dropped-event-is-counted"
title = "An event the ring buffer could not take is counted, never lost in silence"
error_class = "Sending events to user space without checking whether the buffer took them, so that when the consumer falls behind events disappear and the data looks complete"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, BPF > BPF ring buffer, Motivation and Semantics and APIs; kernel/bpf/ringbuf.c at master (__bpf_ringbuf_reserve returns NULL when there is no space) -- read 2026-12-21. The map type was observed in the running kernel's BTF; nothing was loaded"
status = { kind = "partial", by = "compiler:bpf_checked.h + lint:drop_uncounted.cocci", uncovered = "whether a drop that is counted reaches the person who reads the data", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. The kernel documentation says that when the ring buffer is full, 'reservation fails, no blocking', and ringbuf.c returns NULL. BPF_MAP_TYPE_RINGBUF is in the BTF of WSL2 kernel 6.6.114. A program cannot wait for the consumer, so the only choices are to drop the event and count it, or to drop it unseen."
+++

A BPF program cannot block. When the buffer is full, the event is gone. The only question is whether
anything records that it went.

```c
__u64 dropped;                                   /* .bss: read by the loader */

struct event *e = bpf_ringbuf_reserve(&events, sizeof(*e), 0);
if (!e) {
        __sync_fetch_and_add(&dropped, 1);
        return 0;
}
/* fill *e */
bpf_ringbuf_submit(e, 0);
```

* **Use `BPF_MAP_TYPE_RINGBUF` (5.8 and later) instead of the perf buffer.** It is shared across
  CPUs and keeps events in order. A perf buffer is one buffer per CPU, which wastes memory and
  reorders events between CPUs.
* **Count every failed `bpf_ringbuf_reserve` and `bpf_ringbuf_output`**, and report the count with
  the data.
* **On a perf buffer, pass a `lost_cb` to `perf_buffer__new`.** The kernel reports lost samples
  only to that callback.
* **Size the buffer from the longest consumer stall you accept.** Multiply that stall by the peak
  event rate and the record size. The size is a power of two and a multiple of the page size.
* **Treat a nonzero drop count as an incomplete data set**, and never report a rate or a total
  from it as if it were whole.

Failure-mode check: **if the consumer stalls for one second, how many events are lost, and which
number says so?**

This is the bounded half of `[R:a-queue-without-a-bound-has-no-overload-behaviour]`: refusal, made
visible. The same refusal on a map update is `[R:a-full-map-refuses-the-update]`.
