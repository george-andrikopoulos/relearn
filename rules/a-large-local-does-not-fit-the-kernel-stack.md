+++
tag = "R:a-large-local-does-not-fit-the-kernel-stack"
title = "Keep a large structure off the kernel stack"
error_class = "Declaring a large structure, array or crypto descriptor as a local variable in a module, as in user space, although the whole call chain has one small fixed stack"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits lustre 8e9abba63; drbd 5b277b60; lttng-modules 9005f76; wireguard-linux-compat 72d89c6, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "compiler:Kbuild.checked, -Wframe-larger-than + pack-detector:stack-chain.py depth + pack-detector:stack-chain.py recursion", uncovered = "whether the callers above the module and calls through pointers leave it enough stack", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Four modules moved large locals to the heap or split a function after a frame-size warning. The warning was reproduced against the 7.0.14 tree."
+++

On x86-64 a kernel thread has 16 KB of stack for the whole chain: the system call, the file system, the block
layer and your function. It does not grow.

```c
struct cfg { char name[64]; u32 nid[600]; };

static int __init st_init(void) { struct cfg c; return fill(&c); }
```

```text
st.c:5:66: warning: the frame size of 2656 bytes is larger than 2048 bytes [-Wframe-larger-than=]
```

* **Allocate it with `kmalloc`**, and free it on every way out. `__free(kfree)` does that from 6.5.
* **Set a limit of your own in the module's Makefile, and fail on it**: `-Werror=frame-larger-than=1024`. The
  tree's limit is `CONFIG_FRAME_WARN`, which was 2048 here and 1024 where Lustre and LTTng met it.
* **Build for a 32-bit kernel and with clang too.** DRBD's descriptor passed the limit there, with KASAN.
* **Split a large `switch`.** The locals of its cases can add up in one frame. The ioctl function of LTTng had
  1032 bytes.
* **Do not raise the limit to make the warning go.** WireGuard had set it to 8192, and later removed that line
  and made the frames smaller.
* **Do not recurse over input.** The compiler measures one frame and not the chain.

Failure-mode check: **how many bytes does this function add, and who is already on the stack when it runs?**

Checking the size of the allocation that replaces it is
`[R:an-allocation-from-a-count-uses-the-checked-helpers]`. A limit for nested input is
`[R:nested-input-has-a-depth-limit]`.
