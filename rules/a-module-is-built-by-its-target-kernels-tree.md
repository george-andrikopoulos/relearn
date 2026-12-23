+++
tag = "R:a-module-is-built-by-its-target-kernels-tree"
title = "Build a module with the Kbuild tree of the exact kernel it will load into"
error_class = "Building a module against whatever headers are installed, or with a hand-written gcc line, so that its vermagic, symbol versions and structure layouts belong to another kernel and it is refused at load or, with versioning off, loads and misreads every structure it shares"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/kbuild/modules.rst (Building External Modules) at docs.kernel.org; Ubuntu linux-headers-6.8.0-155-generic .config -- read, and the builds below run on Ubuntu 24.04 under WSL with gcc 13.3.0 and GNU make 4.3, nothing loaded, 2026-12-21"
status = { kind = "partial", by = "pack-detector:module-gate.sh", uncovered = "whether a target kernel without symbol versions has the same configuration", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. On a WSL host running 6.6.114.1-microsoft-standard-WSL2, `make -C /lib/modules/$(uname -r)/build` stopped with No such file or directory, because that kernel ships no build tree. The same module built cleanly against Ubuntu's 6.8.0-155-generic headers, and modinfo gave it the vermagic 6.8.0-155-generic: a module for a kernel other than the one running."
+++

A module carries the identity of the tree that built it. The build succeeds against any tree. The
mismatch shows only when the module is loaded into another kernel.

```text
$ uname -r
6.6.114.1-microsoft-standard-WSL2
$ make -C /lib/modules/$(uname -r)/build M=$PWD modules
make: *** /lib/modules/6.6.114.1-microsoft-standard-WSL2/build: No such file or directory.
$ make -C /usr/src/linux-headers-6.8.0-155-generic M=$PWD modules     # exit 0
$ modinfo hello.ko | grep vermagic
vermagic:       6.8.0-155-generic SMP preempt mod_unload modversions
```

* **Build with `make -C <tree> M=$PWD`**, and a `Kbuild` file holding `obj-m := name.o`. Kbuild
  supplies the flags, the configuration and the symbol versions. A hand-written `gcc` line has
  none of them.
* **Name the tree of the kernel that loads the module.** For the running kernel it is
  `/lib/modules/$(uname -r)/build`. For any other, pass its path in `KDIR`, and fail the build
  when that path is missing.
* **Compare `modinfo` vermagic with the target's `uname -r`** before shipping. A different string
  is a module for a different kernel.
* **Rebuild on every kernel update.** Register the module with DKMS, or with your distribution's
  equivalent, so that the module is rebuilt when a new kernel is installed.
* **Use the compiler the kernel was built with.** Kbuild warns "the compiler differs from the one
  used to build the kernel": the warning is a version mismatch, and plugins and flags can depend
  on the version.
* **Write a Rust module only for a kernel with `CONFIG_RUST`**, using the `rustc` that its
  `CONFIG_RUSTC_VERSION_TEXT` records. Ubuntu's 6.8.0-155 records rustc 1.75.0 and bindgen
  0.65.1. The WSL 6.6.114.1 kernel has no Rust support at all. Not run: no Rust module was built.

Failure-mode check: **which kernel's tree produced this `.ko`, and is that the kernel that loads it?**

Testing the build on the kernel that runs it is `[R:verify-through-production-path]`.
