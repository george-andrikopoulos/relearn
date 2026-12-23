+++
tag = "R:a-full-map-refuses-the-update"
title = "A full BPF map refuses the update, so every update's result is counted"
error_class = "Ignoring the return value of bpf_map_update_elem, so that once a hash map reaches max_entries every new key is dropped and nothing reports it"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel kernel/bpf/hashtab.c at master, alloc_htab_elem (both paths return -E2BIG when full); Linux kernel documentation, BPF > BPF_MAP_TYPE_HASH, with PERCPU and LRU Variants, Usage -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine"
status = { kind = "partial", by = "compiler:bpf_checked.h", uncovered = "whether a tested failure is counted or only dropped", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. In hashtab.c, a preallocated map with an empty freelist and a full non-preallocated map both return ERR_PTR(-E2BIG) from alloc_htab_elem. The program goes on, and nothing outside it sees the key that was never stored."
+++

A hash map holds at most `max_entries` keys. After that, an update with a new key returns `-E2BIG`.
The BPF program carries on, so a map that filled at three in the morning looks like a quiet system.

```c
__u64 map_full;                      /* .bss: read by the loader */

long err = bpf_map_update_elem(&flows, &key, &val, BPF_NOEXIST);
if (err == -E2BIG)
        __sync_fetch_and_add(&map_full, 1);
```

* **Check the result of every `bpf_map_update_elem`**, and count each failure by its error.
* **Delete an entry when its key ends**: on socket close, process exit or flow timeout. A map
  without deletes fills at a rate set by traffic, not by design.
* **Size `max_entries` from the measured number of live keys, with headroom.** A preallocated hash
  map allocates every entry when it is created, so the size is memory you pay at start.
* **Use an LRU hash only where losing an old entry is acceptable.** It evicts by recency, and the
  entry it evicts can be one still in use.
* **Export the counter, and alert when it moves.**

Failure-mode check: **when this map is full, which counter moves, and who reads it?**

A counter nobody reads is `[R:signal-needs-a-consequence]`. The same refusal on an event channel is
`[R:a-dropped-event-is-counted]`.
