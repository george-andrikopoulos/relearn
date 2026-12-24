+++
tag = "R:a-map-walk-is-not-a-snapshot"
title = "Fetch the next key before you delete this one, and expect a walk to repeat"
error_class = "Walking a BPF hash or LPM map with get_next_key and deleting the key just returned, or treating the walk as a snapshot, so the walk starts again, repeats keys or ends early and leaves entries behind"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-23"
origin = "codified"
source = "Commits cilium/ebpf ece30d6; cilium cef0b371c8; calico d584d4df3; bpftrace bfd1c075, diffs read; cilium b5312923d9 and datadog-agent 18a2518408, messages read -- read 2026-12-23"
status = { kind = "partial", by = "lint:walk_after_delete.cocci + lint:map_walk.yml map-iterator-delete + lint:map_walk.yml map-iterator-err", uncovered = "whether a walk in Rust or Python deletes before it steps, and whether a key is counted twice", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Cilium had left entries in an LPM map that it was pruning, and others had walks that repeated or stopped. The counts come from virtual machines on kernels 5.10 to 7.0."
+++

`bpf_map_get_next_key` finds your key and gives the one after it. If your key has gone, a hash map starts again
from the beginning, and an LPM trie goes on from somewhere else.

```c
int err = bpf_map_get_next_key(fd, NULL, &key);
while (!err) {
        __u32 cur = key;
        err = bpf_map_get_next_key(fd, &cur, &key);   /* first the next one */
        bpf_map_delete_elem(fd, &cur);                /* then the delete */
}
```

```text
keys returned from a map of 1000     5.10     6.1    6.6    6.12     7.0
hash, delete then next              48142   47681      -       -   46900
hash, next then delete               1000    1000      -       -    1000
LPM trie, delete then next            500       -    500     500    1000     500 entries left, except on 7.0
LPM trie, next then delete           1000       -   1000    1000    1000
```

Beside a program that added and deleted keys, one walk of the same map on 6.1 returned 6411 keys.

* **Take the next key first, then delete**, or collect the keys and delete them after the walk.
* **Put a limit on the number of steps.** Beside a busy writer the walk may not end soon by itself.
* **Count a key once.** Put the results in a map of your own by key, or a sum counts some of them twice.
* **A key that has gone before the lookup is not an error.** Go on with the next key.
* **Test the error at the end of the walk.** In cilium/ebpf, `Next` returns false both at the end and after
  `ErrIterationAborted`. Read `Err()`.
* **Read in batches when the map is large.** `bpf_map_lookup_batch` takes whole buckets. This was not run.
* **For a consistent picture, change maps.** Let the program write to one of two inner maps, and read the other.

Failure-mode check: **if entries come and go during this walk, which ones are counted twice, and which are
left?**

The order of a hash map in other languages is `[R:a-hash-map-has-no-order]`.
