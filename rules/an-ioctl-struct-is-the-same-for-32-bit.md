+++
tag = "R:an-ioctl-struct-is-the-same-for-32-bit"
title = "Give an ioctl structure one layout, and set compat_ioctl"
error_class = "Putting a pointer, a long or an unaligned 64-bit field in an ioctl structure, or leaving out compat_ioctl, so a 32-bit program on a 64-bit kernel gets ENOTTY or has its bytes read as other fields"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits evdi f4a40e3; ovs 3fbd517ac; zfs f7b939bdb; lttng-modules 4343ec8; cryptodev-linux 3f9fef7, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:ioctl-layout.sh + lint:compat_ioctl.cocci", uncovered = "whether an old structure is translated rightly, and every answer is written in the size of the caller", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Five drivers had added or repaired the 32-bit path after their first release. The example ran on a 7.0.14 kernel in a virtual machine, with an i386 program that makes its own system calls."
+++

A 32-bit program has shorter pointers and longs, and on x86 it aligns a `__u64` to four bytes. Its call arrives
at `compat_ioctl` and not at `unlocked_ioctl`.

```c
struct bad { __u32 id; __u64 len; void *buf; };              /* 24 bytes, and 16 from an i386 program */
struct pad { __u32 id; __u64 len; };                         /* fixed types, and still 16 and 12 */
struct one { __u32 id; __u32 len; __aligned_u64 buf; };      /* 16 and 16 */

case ONE_SET:
        if (copy_from_user(&o, (void __user *)arg, sizeof(o))) return -EFAULT;
        return take(o.id, o.len, u64_to_user_ptr(o.buf));

        .unlocked_ioctl = kc_ioctl,
        .compat_ioctl   = compat_ptr_ioctl,
```

```text
i386 program               no compat_ioctl   with compat_ptr_ioctl
struct bad, _IOW           ENOTTY            ENOTTY: _IOW puts the size in the number, so the number differs
struct bad, _IO            ENOTTY            the driver read len 18434160128769916928 and a wild pointer
struct pad, _IOW           ENOTTY            ENOTTY
struct one, _IOW           ENOTTY            ok
```

* **Use only `__u32`, `__s32`, `__aligned_u64` and the like**, and order the fields so that no hole appears.
* **Carry a pointer as `__aligned_u64`**, and open it with `u64_to_user_ptr`. Fill it with
  `(uintptr_t)p`. A direct cast to `__u64` with `gcc -m32` extends the sign, so a high address comes out wrong.
* **Set `.compat_ioctl = compat_ptr_ioctl`** when every structure has one layout. No other code is needed.
* **Hold it with an assertion** in the shared header: `_Static_assert(sizeof(struct one) == 16, "ABI")`. Compile
  it with `-m32` and without.
* **Translate an old structure that has already shipped.** Define `struct compat_x`, copy it field by field, and
  use `compat_ptr` on its pointers.
* **Write with the matching size too.** LTTng wrote a `long` where the caller had room for 32 bits.
* **Put the size in the number with `_IOW`.** Then a wrong layout is refused and not misread, as the table
  shows.

Failure-mode check: **what does `sizeof` say about this structure with `-m32`?**

Zeroing the structure that goes back is `[R:a-struct-for-user-space-is-zeroed-first]`.
