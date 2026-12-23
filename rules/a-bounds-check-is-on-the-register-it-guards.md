+++
tag = "R:a-bounds-check-is-on-the-register-it-guards"
title = "A bounds check counts only on the register the access uses"
error_class = "Writing a bounds check that is correct in C, which the compiler moves, narrows or applies to a copy of the value, so the verifier sees an access with no bound and rejects a program that is safe"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "libbpf src/bpf_helpers.h, the comment on barrier_var, at master; Linux kernel documentation, BPF > eBPF verifier (register value tracking) -- read 2026-12-21; compiled with clang 18 to 22 at -mcpu v2, v3 and v4 and loaded in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23, which corrected the place of the barrier; extended from commits tetragon 7faff8272; falcosecurity/libs 00916225, read 2026-12-23"
status = { kind = "partial", by = "pack-test:load-matrix.sh", uncovered = "whether every kernel and compiler it ships with is in the load matrix", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. libbpf ships barrier_var for this case, and its comment names the cause: the compiler 'might often delay or even omit 32-bit to 64-bit casting of a variable, making some code patterns unverifiable'."
+++

The verifier tracks bounds per register, not per C variable. The compiler is free to check one copy
of a value and index with another, or to check the 32-bit value and index with its 64-bit
extension. The C is correct, but the verifier sees no bound on the register the access uses.

```c
__u32 i = e->slot;                /* from the event: unbounded */
barrier_var(i);                   /* the compiler can no longer widen or split i after this */
if (i >= MAX_SLOTS)
        return 0;
struct slot *s = &slots[i];
```

* **Check the bound immediately before the access, on the same variable.** Code between the two
  gives the compiler room to split them.
* **Put `barrier_var(v)` before the check**, when the verifier still reports the bound lost. After the check
  it does harm to a 32-bit value: the compiler must widen `v` again, and the two shifts that do so lose
  the bound. With `-mcpu=v2`, the default of clang 18 and 19, all six kernels tried refused that form
  (`unbounded memory access`). With the barrier first, all six accepted it.
* **Use a 64-bit type for an index.** Mixing widths is the case the libbpf comment names. The barrier then
  works in either place.
* **Name `-mcpu` in the build.** The default is v3 from clang 20, and the same source gives other code.
* **Mask with `& (N - 1)` where `N` is a power of two.** A mask bounds the value in the same
  instruction that produces it.
* **Where the compiler drops your mask, write it in inline assembly**, on the line before the access. It had
  proved the mask useless from facts the verifier does not have. Tetragon had to do this (7faff8272).
* **Re-run the load after every clang upgrade**, because the same source can compile differently.

Failure-mode check: **is the bounds check on the very register the access uses, or on a copy the
compiler was free to make?**

How to find which register lost its bound is `[R:a-verifier-rejection-is-read-at-its-instruction]`.
