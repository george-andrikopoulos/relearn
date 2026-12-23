+++
tag = "R:a-kfunc-is-probed-on-the-running-kernel"
title = "A kfunc or BPF feature is probed on the kernel it runs on, not assumed from the build host"
error_class = "Calling a kfunc, helper or map type because the build host's headers declare it, so that on an older or newer kernel the whole object fails to load, or loads without the feature"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, BPF > BPF Kernel Functions (kfuncs), 1. Introduction and 3. kfunc lifecycle expectations; libbpf src/bpf_helpers.h (bpf_ksym_exists, __ksym) at master -- read 2026-12-21. The helper and kfunc counts were observed on the running kernel's BTF; the C was not compiled"
status = { kind = "partial", by = "pack-detector:object-gate.sh + pack-test:load-matrix.sh", uncovered = "whether a program that loads without the feature says so", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. On WSL2 kernel 6.6.114, the helper enum in the kernel's BTF and in the 6.8 UAPI header (linux-libc-dev 6.8.0-155) both end at id 211: new capability no longer arrives as helpers. It arrives as kfuncs such as bpf_rcu_read_lock and bpf_task_acquire, both present in this kernel's BTF, and the kernel documentation says a kfunc 'will never have any hard stability guarantees'."
+++

A header on the build host says what that host's kernel offered, and says nothing about the target.
Helpers are a stable interface, but the list stopped growing. Kfuncs are not stable. The
kernel documentation says they "can change from one kernel release to another".

```text
running kernel helpers: max id 211 | build-host header helpers: max id 211
kfunc bpf_rcu_read_lock    present in BTF       # kernel 6.6.114
```

```c
extern void bpf_rcu_read_lock(void) __ksym __weak;
extern void bpf_rcu_read_unlock(void) __ksym __weak;

if (bpf_ksym_exists(bpf_rcu_read_lock)) {   /* resolved at load, pruned if absent */
        bpf_rcu_read_lock();
        /* the path that needs it */
        bpf_rcu_read_unlock();
}
```

* **Declare every kfunc `__ksym __weak`, and call it only under `bpf_ksym_exists`.** A kfunc that is
  not weak and is missing fails the load of the whole object. libbpf's macro refuses at compile
  time a symbol that is not weak.
* **Gate helpers and map types inside the program with `bpf_core_enum_value_exists`.** The verifier
  removes the branch the running kernel cannot take.
* **Probe in the loader at start, with `libbpf_probe_bpf_helper`, `libbpf_probe_bpf_map_type` and
  `libbpf_probe_bpf_prog_type`.** Then choose a path, or refuse with the missing feature named.
* **Pin the kernel range a kfunc was tested on**, and treat a kernel outside it as untested. Its
  signature can change without a deprecation you will see.

Failure-mode check: **on the oldest and the newest kernel this ships to, which call fails the load,
and does the loader name it?**

That the load is tried on those kernels is `[R:a-bpf-program-loads-on-every-kernel-it-ships-to]`.
