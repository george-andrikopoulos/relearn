+++
tag = "R:a-verifier-rejection-is-read-at-its-instruction"
title = "A verifier rejection is fixed from the register state at the failing instruction"
error_class = "Rewriting a rejected program until the verifier accepts it, without reading what the log says about the failing register, so that the fix holds by accident and the next compiler or kernel undoes it"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, BPF > eBPF verifier; libbpf src/libbpf.h (bpf_object_open_opts.kernel_log_level, bpf_program__set_log_level) at master -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. libbpf's own comment on kernel_log_level: at level 0 it loads without a log and retries with log_level=1 on any error, so the log of a failed load is already captured. The usual loss is in reading it: only the last line is quoted."
+++

The last line of a verifier log names the symptom, such as `R2 invalid mem access 'scalar'`. The
cause is earlier, at the instruction where that register lost its type or its bounds. A fix made
without finding that instruction holds only while the compiler keeps the same code.

```c
LIBBPF_OPTS(bpf_object_open_opts, opts,
        .kernel_log_level = 2,      /* full log: register state at each instruction */
);
struct probe_bpf *skel = probe_bpf__open_opts(&opts);
```

* **Read the log backwards from the failing instruction** to where the register last changed
  type: a pointer turned into a scalar, or a bound that was lost.
* **Map the instruction to the source** with `llvm-objdump -d -l` on the object, so you know which
  source line the compiler turned into it.
* **Name the fix by the register state it changes.** Write the reason in a comment, such as "keeps
  the bound on r2", not "reordered until it loaded".
* **Record the processed-instruction count with `veristat`** for each program, so a change that
  moves it towards the limit shows up in review.

Failure-mode check: **which register, at which instruction, did this change fix, and would the next
clang release keep it fixed?**

The commonest cause found this way is `[R:a-bounds-check-is-on-the-register-it-guards]`.
