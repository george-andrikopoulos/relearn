+++
tag = "R:a-gpl-only-symbol-needs-a-gpl-module"
title = "Declare the module's real licence, and check which of the symbols it calls are GPL-only, before choosing that licence"
error_class = "Writing a module under a licence the kernel treats as GPL-incompatible, or with no MODULE_LICENSE at all, and calling symbols exported with EXPORT_SYMBOL_GPL, so that the build stops at modpost, or the licence is faked to get past it"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org, and Module.symvers in Ubuntu linux-headers-6.8.0-155-generic -- read, and the builds below run with gcc 13.3.0 and GNU make 4.3 under WSL, nothing loaded, 2026-12-21"
status = { kind = "partial", by = "compiler:modpost + pack-detector:module-gate.sh --source", uncovered = "whether the licence that the source and MODULE_LICENSE both state is true", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. Against 6.8.0-155-generic, a module with MODULE_LICENSE(\"Proprietary\") calling debugfs_create_dir and debugfs_remove stopped at modpost: GPL-incompatible module gplsym.ko uses GPL-only symbol, once for each. A module with no MODULE_LICENSE stopped with missing MODULE_LICENSE()."
+++

The licence is part of the build, not a comment. modpost compares it with the export type of every
symbol the module calls, and stops.

```text
$ grep -P '\tdebugfs_create_dir\t' Module.symvers
0x9cecfd19      debugfs_create_dir      vmlinux EXPORT_SYMBOL_GPL
$ make -C linux-headers-6.8.0-155-generic M=$PWD modules
ERROR: modpost: GPL-incompatible module gplsym.ko uses GPL-only symbol 'debugfs_remove'
ERROR: modpost: GPL-incompatible module gplsym.ko uses GPL-only symbol 'debugfs_create_dir'
```

* **Write `MODULE_LICENSE` with the licence the code is really under.** Without it the build
  stops: "missing MODULE_LICENSE()".
* **Check every symbol you call in the target's `Module.symvers`** before deciding the licence.
  The fourth column says `EXPORT_SYMBOL` or `EXPORT_SYMBOL_GPL`.
* **Recheck on each kernel release.** An export can change from `EXPORT_SYMBOL` to
  `EXPORT_SYMBOL_GPL`, or be removed (`[R:an-in-kernel-api-is-checked-per-release]`).
* **Never declare "GPL" for code that is not under it**, and never look a symbol up by address
  to get around an export. Both put the licence question in front of a lawyer, not a compiler.
* **Export your own symbols with `EXPORT_SYMBOL_GPL`**, and add a namespace with
  `EXPORT_SYMBOL_NS_GPL` when only your own modules call them.
* **Expect a taint flag** when a module with a non-GPL licence loads. The flag, `P`, goes into
  every oops report. The kernel's documentation warns that developers often ignore reports from a
  tainted kernel.

Failure-mode check, for each call into the kernel: **how is this symbol exported in the target tree, and does the module's licence permit it?**
