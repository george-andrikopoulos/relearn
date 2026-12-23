+++
tag = "R:a-module-is-tested-on-a-debug-kernel"
title = "Test a module on a kernel built with lockdep, the atomic-sleep check and KASAN, because a distribution kernel has none of them"
error_class = "Testing a module only on a distribution or production kernel, where the lock, sleep and memory checkers are compiled out, so that a passing test is evidence of nothing those checkers would have reported"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/dev-tools/kunit/start.rst at docs.kernel.org; lib/Kconfig.debug and the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read 2026-12-21; run 2026-12-23 on a 7.0.14 kernel built with these options and on Ubuntu 7.0.0-56, in virtual machines: the first reported each mistake, the second none; KUnit run the same day on User Mode Linux and i386, 7.0.14"
status = { kind = "partial", by = "pack-detector:debug-kernel-gate.sh config + pack-detector:debug-kernel-gate.sh log", uncovered = "whether the test reaches the paths that the checkers should watch", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. Ubuntu's 6.8.0-155-generic config has CONFIG_PROVE_LOCKING, CONFIG_DEBUG_ATOMIC_SLEEP, CONFIG_KASAN and CONFIG_KUNIT all unset. The WSL 6.6.114.1 kernel has those four, CONFIG_KCSAN and CONFIG_DEBUG_KMEMLEAK unset too. Neither kernel can report a sleep in atomic context, a lock-order inversion or an out-of-bounds write."
+++

The checkers that find kernel bugs cost speed, so distribution kernels leave them out. A module
that passes its tests there was never checked for what they find.

```text
$ grep -E '^# CONFIG_(PROVE_LOCKING|DEBUG_ATOMIC_SLEEP|KASAN|KUNIT) ' \
      linux-headers-6.8.0-155-generic/.config
# CONFIG_KASAN is not set
# CONFIG_PROVE_LOCKING is not set
# CONFIG_DEBUG_ATOMIC_SLEEP is not set
# CONFIG_KUNIT is not set
```

* **Build a test kernel with the checkers on**: `CONFIG_PROVE_LOCKING` for lock order and
  context, `CONFIG_DEBUG_ATOMIC_SLEEP` for sleeping in atomic context, `CONFIG_KASAN` for
  out-of-bounds and use-after-free, and `CONFIG_DEBUG_KMEMLEAK` for leaks.
* **Run it in a virtual machine**, never on a host other people use. A module that oopses takes
  the whole kernel, and every session on it, down with it.
* **Load and unload the module in a loop** on that kernel, under load. Unload races
  (`[R:exit-waits-for-everything-init-started]`) appear only on unload.
* **Write the module's pure logic as KUnit tests**, and run them with
  `tools/testing/kunit/kunit.py run` in a User Mode Linux kernel, the default, or under QEMU.
  They need no hardware. For 7.0.14 the first run took 138 s, build included, and the tests 0.1 s.
* **Run the same tests with `--arch=i386` too.** A `long` has 32 bits there, and `jiffies` wraps five minutes
  after boot (`[R:jiffies-are-compared-with-time-after]`). That run took 204 s in QEMU.
* **Treat any lockdep or KASAN report as a failure**, even when the test passed. The checker
  reports a bug that has not yet happened.
* **Boot again after a lockdep report.** Lockdep turns itself off after the first one, so later runs in the
  same boot are clean for no reason. Run each test in its own boot.
* **Check `/proc/sys/kernel/tainted` after each run.** A taint the run caused is a finding.

Failure-mode check: **which checker in the kernel this test ran on could have reported the bug, and was it compiled in?**

The same argument for unsafe Rust, where the checker is Miri, is `[R:unsafe-code-runs-under-miri]`.
