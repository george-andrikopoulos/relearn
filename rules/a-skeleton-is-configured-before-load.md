+++
tag = "R:a-skeleton-is-configured-before-load"
title = "A program's read-only configuration is set before load, because load freezes it"
error_class = "Writing a `const volatile` configuration value after the skeleton or aya loader has loaded the program, so the write faults or never reaches the program, which keeps the value it was verified with"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "libbpf src/libbpf.c at master: bpf_object__populate_internal_map ('Freeze .rodata and .kconfig map as read-only from syscall side') and the re-mmap() with PROT_READ for a BPF_F_RDONLY_PROG map after load; aya-rs/aya at main, aya/src/bpf.rs (EbpfLoader::set_global: with must_exist true, load fails with ParseError::SymbolNotFound) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine"
status = { kind = "partial", by = "lint:skeleton_late_write.cocci", uncovered = "whether a loader outside C, or one that loads in another function, writes too late", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. In libbpf.c, load freezes .rodata with bpf_map_freeze, then maps the skeleton's copy again with PROT_READ, so a write through skel->rodata after load faults. Before load, the same write is how the verifier learns the value and removes the branches it rules out."
+++

A `const volatile` global sits in `.rodata`. The loader can write it between open and load. At load
the verifier reads it as a constant and prunes the code it rules out. Then libbpf freezes the map, so
the value is fixed for the program's life.

```c
/* probe.bpf.c */
const volatile bool filter_tgid = false;
const volatile __u32 target_tgid;

/* loader.c */
struct probe_bpf *skel = probe_bpf__open();
skel->rodata->filter_tgid = true;        /* before load: the verifier sees it */
skel->rodata->target_tgid = tgid;
probe_bpf__load(skel);
/* after load, a write to skel->rodata faults: the page is PROT_READ */
```

* **Write every `rodata` value between open and load**, in one function, so the order is visible.
* **Use `const volatile` for what is fixed for the program's life.** The verifier then removes the
  dead branches, and the program on the hot path is shorter.
* **Put configuration that changes at run time in `.bss`, `.data` or a map**, and read it in the
  program on every run.
* **With aya, call `EbpfLoader::set_global` with `must_exist` true.** A misspelled name then fails
  the load and is not set on nothing.

Failure-mode check: **is every write to this program's read-only data before the load call, and
does a misspelled name fail the load?**
