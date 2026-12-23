---
name: domain-kernel-module
description: "Engineering discipline for working in kernel-module. Covers: a gpl only symbol needs a gpl module; a message on a hot path is rate limited; a module is built by its target kernels tree; a module is signed for the kernel that enforces it; a module is tested on a debug kernel; a spinlock disables every context that takes it; a struct for user space is zeroed first; a user pointer is copied once and checked; an allocation from a count uses the checked helpers; an error pointer is tested with is err; an in kernel api is checked per release; exit waits for everything init started; init unwinds in reverse what it did; nothing sleeps in atomic context"
---

# domain: kernel-module rules

## Declare the module's real licence, and check which of the symbols it calls are GPL-only, before choosing that licence [R:a-gpl-only-symbol-needs-a-gpl-module]

> Written down from Linux Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org, and Module.symvers in Ubuntu linux-headers-6.8.0-155-generic -- read, and the builds below run with gcc 13.3.0 and GNU make 4.3 under WSL, nothing loaded, 2026-12-21.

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

## Rate-limit every kernel message on a path that runs per packet, per interrupt or per request [R:a-message-on-a-hot-path-is-rate-limited]

> Written down from Linux Documentation/core-api/printk-basics.rst at docs.kernel.org; include/linux/ratelimit_types.h in Ubuntu linux-headers-6.8.0-155-generic; /proc/sys/kernel/printk_ratelimit on WSL 6.6.114.1 -- read 2026-12-21; no flood was reproduced; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21.

A message is cheap until the condition that prints it happens at event rate. Then it fills the log,
and a legacy console flushes it synchronously on the CPU that printed.

```c
static irqreturn_t demo_irq(int irq, void *data)
{
	if (unlikely(!demo_ready(data))) {
		dev_err_ratelimited(dev, "irq before ready\n");   /* 10 per 5 s here */
		return IRQ_NONE;
	}
	/* the handler's work */
	return IRQ_HANDLED;
}
```

* **Use `pr_*_ratelimited` or `dev_*_ratelimited`** for any message on a per-event path. Each
  call site has its own limit: 10 messages every 5 seconds by default in 6.8.
* **Use `pr_*_once` or `dev_*_once`** for a condition that needs to be reported once per boot.
* **Use `pr_debug` or `dev_dbg` for tracing**, which compiles to nothing, or with
  `CONFIG_DYNAMIC_DEBUG` to a site switched off until someone enables it.
* **Count, and report the count.** A statistic in debugfs or a counter says how often it
  happened. A rate-limited log says only that it did.
* **Use a trace event for permanent output on a hot path**, as printk-basics.rst recommends.
  `trace_printk` is for temporary debugging, and the same page says it must not appear in
  mainline code.
* **Print a kernel address with `%p`**, which is hashed. `%px` prints it raw and hands an attacker
  the layout that KASLR hides.

Failure-mode check, for each message: **if the condition that prints this held on every event, how many lines a second would it write, and on which CPU?**

The userspace form of a log write on a bounded path is `[R:no-syscall-on-a-bounded-path]`.

## Build a module with the Kbuild tree of the exact kernel it will load into [R:a-module-is-built-by-its-target-kernels-tree]

> Written down from Linux Documentation/kbuild/modules.rst (Building External Modules) at docs.kernel.org; Ubuntu linux-headers-6.8.0-155-generic .config -- read, and the builds below run on Ubuntu 24.04 under WSL with gcc 13.3.0 and GNU make 4.3, nothing loaded, 2026-12-21.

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

## Sign a module with a key the target kernel trusts, and test the load where signatures are enforced [R:a-module-is-signed-for-the-kernel-that-enforces-it]

> Written down from Linux Documentation/admin-guide/module-signing.rst and Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org; kernel/module/signing.c at torvalds/linux tag v6.8; the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1 -- read, and modinfo run on a module built against the 6.8 headers, 2026-12-21; nothing was signed or loaded.

Whether an unsigned module loads is decided by the target machine, not by the build. A test on a
kernel that never checks signatures says nothing about one that does.

```text
WSL 6.6.114.1:        # CONFIG_MODULE_SIG is not set           never checks
Ubuntu 6.8.0-155:     CONFIG_MODULE_SIG=y                       checks
                      # CONFIG_MODULE_SIG_FORCE is not set      refuses only in lockdown
$ modinfo hello.ko    # built against the 6.8 headers: no signer, no sig_key fields
```

* **Find out whether the target enforces signatures** before the first build: its
  `CONFIG_MODULE_SIG_FORCE` or `module.sig_enforce`, whether it boots with Secure Boot, and its
  lockdown state in `/sys/kernel/security/lockdown`.
* **Sign with `scripts/sign-file`** from the target's tree: hash, private key, certificate, module.
  Ship the certificate to the target through MOK enrolment or the kernel's built-in keyring.
* **Let DKMS sign on rebuild**, with a key enrolled once per machine. A module rebuilt for a new
  kernel needs a new signature.
* **Sign after stripping, never before.** The signature is appended outside the ELF container,
  and stripping a signed module breaks it.
* **Keep the private key off the build machines that do not need it.** Anyone with the key can
  load code into every kernel that trusts it.
* **Test one load on a machine that enforces**, with the shipped artefact. A permissive kernel
  loads an unsigned module and only marks it with the taint flag `E`.

Failure-mode check: **on the machine this module ships to, what refuses it, and has this exact file been loaded there?**

Testing through the target's own load path is `[R:verify-through-production-path]`.

## Test a module on a kernel built with lockdep, the atomic-sleep check and KASAN, because a distribution kernel has none of them [R:a-module-is-tested-on-a-debug-kernel]

> Written down from Linux Documentation/dev-tools/kunit/start.rst at docs.kernel.org; lib/Kconfig.debug and the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read 2026-12-21; run 2026-12-23 on a 7.0.14 kernel built with these options and on Ubuntu 7.0.0-56, in virtual machines: the first reported each mistake, the second none.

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
  They need no hardware.
* **Treat any lockdep or KASAN report as a failure**, even when the test passed. The checker
  reports a bug that has not yet happened.
* **Boot again after a lockdep report.** Lockdep turns itself off after the first one, so later runs in the
  same boot are clean for no reason. Run each test in its own boot.
* **Check `/proc/sys/kernel/tainted` after each run.** A taint the run caused is a finding.

Failure-mode check: **which checker in the kernel this test ran on could have reported the bug, and was it compiled in?**

The same argument for unsafe Rust, where the checker is Miri, is `[R:unsafe-code-runs-under-miri]`.

## Take a lock shared with an interrupt or a softirq with the variant that disables that context [R:a-spinlock-disables-every-context-that-takes-it]

> Written down from Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), Locking Between User Context and Softirqs, Hard IRQ Context, and the minimum-requirements table, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; each wrong form reported by lockdep, and the _bh and irqsave forms clean, on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

A spinlock does not stop the CPU from being interrupted. If the interrupt handler takes the lock
its own CPU already holds, it spins, and the holder never runs again to release it.

```c
/* process context */
spin_lock(&dev->lock);             /* the IRQ can arrive here, on this CPU */
dev->pending++;
spin_unlock(&dev->lock);

/* interrupt handler */
spin_lock(&dev->lock);             /* spins on its own CPU: deadlock */

/* process context, fixed */
unsigned long flags;
spin_lock_irqsave(&dev->lock, flags);
dev->pending++;
spin_unlock_irqrestore(&dev->lock, flags);
```

* **List every context that touches the data** before choosing the lock: process, softirq,
  tasklet, timer, hard interrupt.
* **Shared with a hard interrupt**: take `spin_lock_irqsave` outside the handler. Inside the
  handler a plain `spin_lock` is enough: Linux runs a hard interrupt handler with interrupts off
  on its CPU.
* **Shared with a softirq, tasklet or timer**: take `spin_lock_bh` in process context.
* **Process context only, and the section may sleep**: use a mutex.
* **Prefer `irqsave` to `irq`** where you cannot prove that interrupts are on when the function is
  entered. `spin_unlock_irq` turns them on whatever they were before.
* **Hold a spinlock for a few lines and across no call** you have not read. The locking guide
  says five lines, with accessors such as `readb()` the only calls.
* **Say which lock guards which field, with `__guarded_by(&lock)`**, and build the file with clang 22 on a 7.0
  tree (`CONTEXT_ANALYSIS_name.o := y`). An access without the lock and a return that keeps it are then
  compile errors under `-Werror`. It does not know about interrupts: lockdep does.
* **Take two locks in one documented order everywhere.** Lockdep reports an order that is
  reversed anywhere, even when the deadlock has never happened.

Failure-mode check, for each lock: **which contexts take it, and does every one of them stop the others from interrupting it on its CPU?**

What may not be called under any spinlock is `[R:nothing-sleeps-in-atomic-context]`.

## Zero a whole struct with memset before filling the fields that are copied to user space [R:a-struct-for-user-space-is-zeroed-first]

> Written down from The .config of Ubuntu linux-headers-6.8.0-155-generic and /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read, and the program below run as userspace C built with gcc 13.3.0 under WSL, 2026-12-21; extended from commits rtw88 caa6a79, read 2026-12-23; the copies run in a module on a 7.0.14 debug kernel in a virtual machine, gcc 15.2.0, 2026-12-23.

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

## Copy user memory in once with copy_from_user, and return -EFAULT when any byte was not copied [R:a-user-pointer-is-copied-once-and-checked]

> Written down from include/linux/uaccess.h and include/linux/compiler_types.h (where, for sparse, __user is noderef and address_space(__user)) in Ubuntu linux-headers-6.8.0-155-generic; Linux Documentation/kernel-hacking/locking.rst and Documentation/dev-tools/sparse.rst at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; run on a 7.0.14 debug kernel in a virtual machine, with sparse built from git and smatch, 2026-12-23.

`copy_from_user` returns how many bytes it could not copy. A handler that returns that number
reports a partial copy to user space as a positive success.

```c
static long demo_ioctl(struct file *f, unsigned int cmd, unsigned long arg)
{
	struct demo_req req;

	if (copy_from_user(&req, (void __user *)arg, sizeof(req)))
		return -EFAULT;            /* not: return copy_from_user(...) */
	if (req.len > DEMO_MAX_LEN)        /* check the kernel copy, never the user one */
		return -EINVAL;
	return demo_run(f->private_data, &req);
}
```

* **Never dereference a `__user` pointer.** Use `copy_from_user`, `copy_to_user`, `get_user` or
  `put_user`, which check the address and survive a fault.
* **Turn any nonzero return into `-EFAULT`.** The return value is a count of bytes, never an
  error code.
* **Copy once, then check and use the kernel copy.** Reading a length from user memory, checking
  it, and reading it again lets another thread change it between the two reads.
* **Copy outside any spinlock.** A user copy can fault a page in, and that can sleep
  (`[R:nothing-sleeps-in-atomic-context]`).
* **Mark every user pointer `__user` and run `make C=1`.** Sparse then reports a user pointer
  used as a kernel one. The compiler alone does not. A cast from the `unsigned long` of an ioctl hides it:
  `*(u32 *)arg` gave no report, so cast to a `__user` type first.
* **Read the build log for `sparse is not available or not up to date`.** The 7.0 tree refused the sparse 0.6.4
  that Ubuntu ships, checked nothing, and the build ended with status 0.
* **Size the copy from the kernel type**, `sizeof(req)`, never from a length the user passed.

Failure-mode check, for each user pointer: **between the copy and the last use, can user space change the value this code checked?**

Checking the kernel copy and nothing else is `[R:parse-dont-validate]` at the user boundary.

## Size an allocation from a count with kmalloc_array, kvmalloc_array or struct_size, never with open multiplication [R:an-allocation-from-a-count-uses-the-checked-helpers]

> Written down from Linux Documentation/process/deprecated.rst, open-coded arithmetic in allocator arguments, and Documentation/core-api/dma-api-howto.rst, at docs.kernel.org; include/linux/slab.h and include/linux/overflow.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the arithmetic below run as a userspace program built with gcc 13.3.0 under WSL, 2026-12-21; both allocations made in a module on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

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

## Test a pointer from a function that returns ERR_PTR with IS_ERR, and read that function's failure convention first [R:an-error-pointer-is-tested-with-is-err]

> Written down from include/linux/err.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and its macros copied into a userspace program built with gcc 13.3.0 under WSL and run, 2026-12-21; nothing was loaded; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; a duplicate debugfs_create_dir returned 0xffffffffffffffef on a 7.0.14 kernel in a virtual machine, 2026-12-23.

An error pointer is not `NULL`. It is the errno, negated, cast to an address in the last 4095
bytes of the address space. A `NULL` test passes it on as a valid pointer.

```text
ERR_PTR(-ENOMEM) = 0xfffffffffffffff4, !p = 0, IS_ERR = 1, PTR_ERR = -12
```

```c
cls = class_create("demo");
if (!cls)                       /* never true: failure is ERR_PTR */
	return -ENOMEM;
if (IS_ERR(cls))                /* the test this function needs */
	return PTR_ERR(cls);
```

* **Read the failure convention of each function you call**, in its kernel-doc or its body.
  `class_create`, `debugfs_create_dir` and `kthread_run` return `ERR_PTR`. `kmalloc` returns
  `NULL`.
* **Test with `IS_ERR` and return `PTR_ERR`**, the callee's own error, unchanged.
* **Use `IS_ERR_OR_NULL` only where the function documents both.** Used as a habit, it hides
  which convention a function really has.
* **Store the pointer only after the test.** A field holding an error pointer is a fault for
  whatever reads it later, such as the exit function.
* **Write your own functions to one convention**, and say which in the kernel-doc `Return:` line.
* **The kernel's own script covers one direction.** `scripts/coccinelle/null/eno.cocci` reports `IS_ERR` on a
  `kmalloc` result. For a `NULL` test on `class_create` write a rule with your own list of functions.
* **Convert an error pointer with `ERR_CAST`** when passing it on as another pointer type.

Failure-mode check, for each returned pointer: **what does this function return when it fails, and does the test on the next line catch that value?**

An error pointer is a sentinel the kernel API imposes on C: the general case is `[R:no-sentinel-values]`.

## Check every in-kernel API against each kernel release the module ships to [R:an-in-kernel-api-is-checked-per-release]

> Written down from Linux Documentation/process/stable-api-nonsense.rst at docs.kernel.org; include/linux/device/class.h at torvalds/linux tag v6.3, and class.h and include/linux/timer.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21.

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

## Module exit stops and waits for every timer, work item, thread and RCU callback before freeing what they use [R:exit-waits-for-everything-init-started]

> Written down from Linux Documentation/RCU/rcubarrier.rst and Documentation/driver-api/basics.rst (the timer_delete_sync and timer_shutdown_sync kernel-doc) at docs.kernel.org; include/linux/timer.h and include/linux/fs.h in Ubuntu linux-headers-6.8.0-155-generic -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23: a timer deleted without waiting gave a KASAN use-after-free, a missing rcu_barrier an oops and a panic, and both waiting forms were clean.

Unloading frees the module's code and data at once. Anything that can still call into it, later, on
another CPU, crashes the kernel when it does.

```c
static void __exit demo_exit(void)
{
	device_destroy(cls, devt);            /* 1. stop new work arriving */
	timer_shutdown_sync(&demo.timer);     /* 2. stop and wait, cannot re-arm */
	cancel_work_sync(&demo.work);
	kthread_stop(demo.thread);
	rcu_barrier();                        /* 3. wait for queued call_rcu */
	kfree(demo.table);                    /* 4. only now free */
	class_destroy(cls);
	unregister_chrdev_region(devt, 1);
}
```

* **Stop new work first**: remove the device node, the sysfs file and the interrupt handler, so
  nothing can queue more.
* **Use the `_sync` form of every cancel**: `timer_shutdown_sync` or `timer_delete_sync`,
  `cancel_work_sync`, `cancel_delayed_work_sync`, `free_irq`. The plain forms return while the
  callback may still be running.
* **Shut down a timer that re-arms itself** with `timer_shutdown_sync`. A plain delete can lose
  the race with the callback arming it again.
* **Call `rcu_barrier()` when the module used `call_rcu()`**, after the last `call_rcu` and before
  the free. `synchronize_rcu()` does not wait for callbacks. Use `srcu_barrier()` for each
  `srcu_struct`.
* **Set `.owner = THIS_MODULE` in every `file_operations`.** The kernel then holds a reference
  to the module while a file is open, so it cannot be unloaded under an open file.
* **Free last, in the reverse order of init**, as `[R:init-unwinds-in-reverse-what-it-did]`
  lays out.

Failure-mode check, for each callback the module registers: **after exit returns, can anything still call it?**

A Tokio service has the same shape of problem: `[R:shutdown-waits-for-what-was-started]`.

## Module init undoes, in reverse order, every step that succeeded before the one that failed [R:init-unwinds-in-reverse-what-it-did]

> Written down from Linux Documentation/process/coding-style.rst, section 7 Centralized exiting of functions, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; extended from commits rtw88 4247a89, 88014fe, 7678cdd, read 2026-12-23; reproduced on a 7.0.14 kernel in a virtual machine, 2026-12-23: without the unwind the second insmod failed with File exists.

When init fails, the kernel frees the module without calling its exit function. Every step that
succeeded before the failure must be undone by init itself.

```c
static int __init demo_init(void)
{
	int ret;

	ret = alloc_chrdev_region(&devt, 0, 1, "demo");
	if (ret)
		return ret;
	cls = class_create("demo");
	if (IS_ERR(cls)) {
		ret = PTR_ERR(cls);
		goto err_unregister_region;
	}
	dev = device_create(cls, NULL, devt, NULL, "demo");
	if (IS_ERR(dev)) {
		ret = PTR_ERR(dev);
		goto err_destroy_class;
	}
	return 0;

err_destroy_class:
	class_destroy(cls);
err_unregister_region:
	unregister_chrdev_region(devt, 1);
	return ret;
}
```

* **Give each acquired resource its own label**, named for what it undoes: `err_destroy_class`,
  not `err2`. Jumping to a label then undoes exactly the steps that succeeded.
* **Order the labels as the reverse of the steps.** A failure at step three jumps past the undo of
  step three and runs those of two and one.
* **Make `exit` the same ladder run from the top.** Exit undoes every step in the same reverse
  order. Write the two together, so that a new step gets its line in both.
* **Register with the outside world last.** A device node, a sysfs file or an interrupt handler
  can be reached the moment it exists. Set up everything it uses before creating it.
* **Return the callee's error**, `PTR_ERR` or `ret`, not a fixed `-ENOMEM`. Whoever loads the
  module sees only this number.
* **When a submit call fails, its completion callback never runs.** Whatever the callback would have
  freed is yours again. rtw88 leaked a buffer for each failed USB write (7678cdd).
* **Use the `devm_` helpers inside a driver's probe** where they exist. The driver core then
  undoes each step in reverse when probe fails or the device goes away.

Failure-mode check, for each `goto`: **if this step fails, which earlier steps stay registered with nothing to remove them?**

The Rust form of this, where `Drop` undoes each step, is `[R:a-handle-closes-itself]`.

## Call nothing that may sleep while holding a spinlock, in an interrupt, or inside an RCU read section [R:nothing-sleeps-in-atomic-context]

> Written down from Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), at docs.kernel.org; include/linux/kernel.h and lib/Kconfig.debug in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

The compiler and modpost do not know which context a function runs in. Only a kernel built with
`CONFIG_DEBUG_ATOMIC_SLEEP` reports the call, and only when the line runs.

```c
spin_lock(&lock);
buf = kmalloc(4096, GFP_KERNEL);   /* may sleep: wait for reclaim */
mutex_lock(&inner);                /* may sleep: wait for the owner */
msleep(1);                         /* sleeps */
left = copy_to_user(arg, &buf, sizeof(buf));   /* may fault a page in */
spin_unlock(&lock);
```

```text
$ make -C linux-headers-6.8.0-155-generic M=$PWD W=1 modules    # exit 0, no warning
```

* **Know the context of every function you write**: process context may sleep. Hard and soft
  interrupt handlers, timer callbacks, code under a spinlock, under `rcu_read_lock()`, or with
  preemption disabled may not.
* **Allocate before taking the lock**, with `GFP_KERNEL`. Where an allocation must happen inside,
  use `GFP_ATOMIC` or `GFP_NOWAIT` and handle `NULL`: these fail under memory pressure, which is
  when they are needed.
* **Copy to and from user space outside the lock.** Copy into a kernel buffer first, then take the
  lock. A user copy can fault a page in, and a fault can sleep.
* **Use a mutex for a section that must sleep**, and take it only from process context.
* **Call `might_sleep()` at the top of a function that may sleep.** On a debug kernel it reports
  every caller in atomic context, even on the runs where nothing actually blocked.
* **Run `smatch -p=kernel` and the kernel's `call_kern.cocci`.** smatch found an `msleep` under a spinlock, and
  the script a `GFP_KERNEL` one call below. Neither found all of our cases, so keep the debug kernel.
* **Treat `vmalloc`, `msleep`, `wait_event` and `schedule` as sleeping.** Each of them can
  block, and so can any function that calls one of them.

Failure-mode check, for each call inside a lock or a handler: **could this function wait for anything, and what else is spinning while it does?**

The choice of lock for each context is `[R:a-spinlock-disables-every-context-that-takes-it]`.

The kernel that reports this class is `[R:a-module-is-tested-on-a-debug-kernel]`.

<!-- relearn:generated v0.1.0 sha256=64fa94b1391c22224b4d6143cc7e4368420097a3372e3e2c6a4e3142c5a17f16 rules=R:a-gpl-only-symbol-needs-a-gpl-module,R:a-message-on-a-hot-path-is-rate-limited,R:a-module-is-built-by-its-target-kernels-tree,R:a-module-is-signed-for-the-kernel-that-enforces-it,R:a-module-is-tested-on-a-debug-kernel,R:a-spinlock-disables-every-context-that-takes-it,R:a-struct-for-user-space-is-zeroed-first,R:a-user-pointer-is-copied-once-and-checked,R:an-allocation-from-a-count-uses-the-checked-helpers,R:an-error-pointer-is-tested-with-is-err,R:an-in-kernel-api-is-checked-per-release,R:exit-waits-for-everything-init-started,R:init-unwinds-in-reverse-what-it-did,R:nothing-sleeps-in-atomic-context -- DO NOT EDIT; regenerate with `relearn build` -->
