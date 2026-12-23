+++
tag = "R:an-in-kernel-api-is-checked-per-release"
title = "Check every in-kernel API against each kernel release the module ships to"
error_class = "Writing a module against an in-kernel function as a tutorial or an older tree showed it, so that it fails to build on the kernel it ships to, or builds against a function that kept its name and changed its meaning"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/process/stable-api-nonsense.rst at docs.kernel.org; include/linux/device/class.h at torvalds/linux tag v6.3, and class.h and include/linux/timer.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21"
status = { kind = "partial", by = "pack-test:build-matrix.sh", uncovered = "whether a function that kept its signature changed its meaning", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. A module calling class_create(THIS_MODULE, name), the form v6.3 still defined as a macro with an owner argument, failed to build against 6.8.0-155-generic with 'too many arguments to function class_create': that tree declares class_create(const char *name). Its timer.h keeps del_timer_sync only as an inline wrapper over timer_delete_sync."
+++

The kernel promises no stable interface inside itself, in source or in binary. A function can lose
an argument, change what it returns, or be renamed in any release.

```c
cls = class_create(THIS_MODULE, "classapi");   /* the v6.3 form */
```

```text
$ make -C linux-headers-6.8.0-155-generic M=$PWD modules
classapi.c:10:15: error: too many arguments to function 'class_create'
```

* **List the kernel releases the module ships to**, by version and distribution. A module has no
  "supported kernels" until someone writes them down.
* **Build against every one of them, in CI.** A build that breaks is the cheap outcome. The costly
  one is a function that kept its signature and changed its meaning, which only reading the
  release's tree finds.
* **Read the API in the target tree**, not in a tutorial or in memory. The header in the tree you
  build against is the only description that is true for that kernel.
* **Put each version test in one compatibility header**, as `#if LINUX_VERSION_CODE >=
  KERNEL_VERSION(6, 4, 0)` around a wrapper. Tests scattered through the driver drift apart.
* **Prefer a feature test to a version test** where the kernel offers one. A distribution kernel
  often backports an API change into an older version number.
* **Upstream the driver** when it can be. Documentation/process/stable-api-nonsense.rst gives this
  as the only way to keep a driver working: the change that breaks an in-tree driver fixes it.

Failure-mode check: **on which listed kernel was this call last compiled, and who read its header there?**

That a tutorial is an inherited claim about the world is `[R:check-the-claim-you-inherit]`.
