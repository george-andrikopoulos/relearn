+++
tag = "R:a-kprobe-names-a-symbol-the-compiler-chose"
title = "A kprobe attaches to a symbol the compiler chose, so prefer a tracepoint or fentry, and check the target"
error_class = "Attaching a kprobe to an internal kernel function by its source name, so that on a kernel where the compiler renamed, cloned or inlined it the attach fails, or attaches and misses the inlined calls"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, Trace > Kernel Probes (Kprobes) and BPF > BPF Type Format (BTF); /proc/kallsyms and /sys/kernel/btf/vmlinux of the running kernel -- read and counted 2026-12-21. On kernel 6.1 in a virtual machine a kprobe on a bare name with only an .isra.0 form failed with No such file or directory, and one on the suffixed name attached, 2026-12-23"
status = { kind = "partial", by = "pack-detector:object-gate.sh --maps", uncovered = "whether some calls to the function were inlined and are missed", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. A read-only count on WSL2 kernel 6.6.114 found 64,002 vmlinux text symbols, 1,565 of them carrying a compiler suffix (.isra, .constprop, .part, .cold). For 1,333 of the functions behind those suffixes, no symbol with the plain source name exists, so a kprobe by that name cannot attach."
+++

A kprobe names a symbol, and the compiler decides the symbols. It can rename a function with a
`.isra.0` or `.constprop.0` suffix, inline it into some callers, or drop it. A tracepoint is placed
by a kernel developer, and an fentry program needs the function's BTF.

```text
$ python3 btf.py                    # kallsyms and BTF; kernel 6.6.114, nothing attached
vmlinux text symbols: 64002 compiler-suffixed (.isra/.constprop/.part/.cold): 1565
suffixed bases with NO bare-name symbol (kprobe by bare name fails): 1333
examples: ['rapl_event_update.isra.0', 'perf_iommu_stop.part.0', ...]
```

* **Use a tracepoint, or `tp_btf`, where one covers the event.** Kernel developers change
  tracepoints rarely and on purpose. That is a habit, not a promise of ABI.
* **Use fentry and fexit next.** They need a BTF `FUNC` entry for the target. On this kernel,
  2,123 plain text symbols had none.
* **Treat a kprobe as tied to one kernel build.** A suffixed name differs between compilers and
  configurations. Record it as a per-kernel value, never a constant.
* **Check the target at start**: find it in `available_filter_functions` or `/proc/kallsyms`, and
  fail with its name. A missing target found at start is cheaper than one found in production.
* **Test that the probe fires for each call path you rely on.** A function inlined into some
  callers attaches cleanly and never fires for those calls.

Failure-mode check: **if the compiler inlines this function into one more caller, which events stop
arriving, and what would tell you?**

Its cost on a hot path is `[R:a-probe-runs-on-the-core-it-traces]`.
