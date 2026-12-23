+++
tag = "R:a-struct-for-user-space-is-zeroed-first"
title = "Zero a whole struct with memset before filling the fields that are copied to user space"
error_class = "Filling a struct field by field, or with a designated initialiser, and copying it to user space, so that its padding carries old kernel stack bytes out, on some kernels and some compilers and not others"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "The .config of Ubuntu linux-headers-6.8.0-155-generic and /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read, and the program below run as userspace C built with gcc 13.3.0 under WSL, 2026-12-21; extended from commits rtw88 caa6a79, read 2026-12-23; the copies run in a module on a 7.0.14 debug kernel in a virtual machine, gcc 15.2.0, 2026-12-23"
status = { kind = "partial", by = "compiler:uapi_record.h + lint:smatch", uncovered = "whether a struct filled in another function, or outside the markers, is zeroed", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. A struct of a u8 and a u64, filled after the stack had been dirtied with 0xAA, carried seven 0xAA padding bytes at -O0, both field by field and with a designated initialiser; memset first gave zeros. At -O2 all three happened to give zeros. Ubuntu's 6.8 kernel sets CONFIG_INIT_STACK_ALL_ZERO, which zeroes such padding; the WSL 6.6 kernel sets CONFIG_INIT_STACK_NONE, which does not."
+++

The compiler need not write a struct's padding. Whether old bytes leak depends on the optimiser
and on the kernel's configuration, so a test that sees zeros proves nothing.

```c
struct reply { u8 kind; u64 value; };          /* 7 bytes of padding after kind */

struct reply r = { .kind = 1, .value = 2 };    /* padding not written */
memset(&r, 0, sizeof(r));                      /* padding zero */
r.kind = 1;
r.value = 2;
```

```text
gcc 13.3.0 -O0, stack dirtied with 0xAA first:
field by field:   01aaaaaaaaaaaaaa0200000000000000
designated init:  01aaaaaaaaaaaaaa0200000000000000
memset first:     01000000000000000200000000000000
```

* **`memset` the struct to zero, then set its fields**, before any `copy_to_user`, `put_user` of
  a struct, netlink message or file read. A designated initialiser zeroes the members it does not
  name, and gcc 13.3.0 at -O0 left the padding unwritten.
* **Do not count on the compiler flag.** The 7.0 kernel builds with `-fzero-init-padding-bits=all` where the
  compiler has it (gcc 15). That covers an initialiser. Field by field, a 7.0 module still sent seven bytes
  of a kernel address: `013b68028088ffff`.
* **Run `smatch -p=kernel`.** It names the hole: `check that 'r' doesn't leak information (struct has a
  hole after 'kind')`.
* **Zero a buffer allocated for user space**: `kzalloc`, never `kmalloc` and a partial fill.
* **Copy back only the bytes you wrote.** A fixed-size copy of a buffer filled to `n` bytes sends
  what lay beyond `n`.
* **The same holds for a device or the air.** A driver that rounds a transfer up to a block sends what
  lies after the frame. Pad and zero it first, as rtw88 now does (caa6a79).
* **Order a user-facing struct so it has no padding**, largest members first, with explicit
  `__u8 reserved[n]` fields that you zero. Padding the compiler never adds cannot leak.
* **Zero it yourself on every kernel, whatever `CONFIG_INIT_STACK_*` says.** Ubuntu 6.8.0-155
  sets `CONFIG_INIT_STACK_ALL_ZERO`. The WSL kernel
  6.6.114.1 sets `CONFIG_INIT_STACK_NONE`. A module that is clean on one leaks on the other.

Failure-mode check, for each struct that reaches user space: **which byte of it did no line of this code write?**

The same hole on the Rust side is `[R:memory-is-written-before-it-is-read]`.
