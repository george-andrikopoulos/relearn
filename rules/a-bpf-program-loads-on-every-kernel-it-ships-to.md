+++
tag = "R:a-bpf-program-loads-on-every-kernel-it-ships-to"
title = "A BPF program is loaded in CI on every kernel it ships to, because each kernel verifies it again"
error_class = "Testing a BPF object by compiling it, or by loading it on one development kernel, so that the verifier on a customer's kernel rejects it or hits the instruction limit in production"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel include/linux/bpf.h at master (BPF_COMPLEXITY_LIMIT_INSNS 1000000); Linux kernel documentation, BPF > eBPF verifier; virtme-ng README at main (vng -r <version> -- <command>) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. The verifier runs at load, on the target kernel, with that kernel's rules and its limit of one million processed instructions. The same object can load on one kernel and be rejected on the next. A build on the developer's machine proves only that clang accepted it."
+++

The verifier is part of the kernel, not the toolchain, so each kernel decides again whether the
object is safe. Its precision, its limits and the helpers it allows all change between releases.
Compiling proves only that clang accepted the code.

```sh
# not run here. Boot each kernel the product supports and load the real object
for k in v5.15 v6.1 v6.6 v6.12; do
        vng -r "$k" -- ./loader --load-and-exit || exit 1
done
```

* **Load the shipped object in CI on each supported kernel**: the oldest, each distribution's LTS
  and the newest. Load it the way production does, with the same loader and options.
* **Track the processed-instruction count with `veristat`** per program and kernel, and fail the
  build when it nears the limit.
* **Pin the clang version, and run the matrix again after any change to it.** A new optimisation
  can produce code the verifier no longer accepts.
* **Run the matrix on each architecture you ship.** JIT and trampoline support differ between
  x86-64 and arm64.

Failure-mode check: **on which kernels did this exact object load, and is the oldest one you ship to
among them?**

The general form is `[R:verify-through-production-path]`, and the same argument on hardware is
`[R:verify-ordering-on-the-weakest-target]`.
