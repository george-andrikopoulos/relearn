+++
tag = "R:an-allocation-from-a-count-uses-the-checked-helpers"
title = "Size an allocation from a count with kmalloc_array, kvmalloc_array or struct_size, never with open multiplication"
error_class = "Computing an allocation size as count times size in open code, so that a large count from user space or a device wraps to a small number, the allocation succeeds, and the loop that fills it writes past its end"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/process/deprecated.rst, open-coded arithmetic in allocator arguments, and Documentation/core-api/dma-api-howto.rst, at docs.kernel.org; include/linux/slab.h and include/linux/overflow.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the arithmetic below run as a userspace program built with gcc 13.3.0 under WSL, 2026-12-21; both allocations made in a module on a 7.0.14 debug kernel in a virtual machine, 2026-12-23"
status = { kind = "partial", by = "compiler:alloc_checked.h + lint:open_multiply.cocci earlier", uncovered = "whether a size computed in another function can wrap", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. With a count of 1073741825 and an element size of 16, both u32 as a header from user space carries them, count * elem gave 16 bytes. __builtin_mul_overflow, which check_mul_overflow in overflow.h expands to, flagged the same product."
+++

A product of two 32-bit values wraps silently. The allocation then succeeds at a size the code
never meant, and a loop bounded by the count overruns it.

```c
u32 count = hdr.count, elem = hdr.elem_size;      /* 1073741825 and 16, from user space */
buf = kmalloc(count * elem, GFP_KERNEL);          /* count * elem == 16: 16 bytes */
buf = kmalloc_array(count, elem, GFP_KERNEL);     /* size_t: 17179869200, no wrap */
```

On a 7.0.14 debug kernel the first form got 16 bytes, and the loop that filled it gave a KASAN
out-of-bounds report. The second form returned `NULL`.

* **Use `kmalloc_array(n, size, gfp)` or `kcalloc`** for an array. Each returns `NULL` when the
  product overflows.
* **Use `struct_size(p, member, count)`** for a structure ending in a flexible array, and
  `array_size(a, b)` where you need the number itself. Both saturate at `SIZE_MAX` on overflow,
  so the allocation fails instead of shrinking.
* **On a 7.0 tree use `kmalloc_objs(*p, n, gfp)` and `kmalloc_flex(*p, member, n, gfp)`.** They take the size
  from the pointer's own type, so a wrong element size cannot be written. `deprecated.rst` asks for them.
* **Use `kvmalloc_array` for an array that can be large.** It falls back to `vmalloc` when no
  contiguous run of pages is free. Free it with `kvfree`. Never pass its memory to
  `dma_map_single`: a `vmalloc` buffer is contiguous only in virtual addresses.
* **Bound the count first** with a limit of your own. A checked multiply stops the wrap, not a
  request for a gigabyte.
* **Copy a sized buffer in with `memdup_user` or `vmemdup_user`**, which allocate and copy in one
  checked step.

Failure-mode check, for each allocation: **if every number in this size came from an attacker, what is the largest and the smallest it can be?**

The Rust side of a size computed from foreign numbers is `[R:a-returned-length-is-checked-against-the-buffer]`.
