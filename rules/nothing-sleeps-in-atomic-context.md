+++
tag = "R:nothing-sleeps-in-atomic-context"
title = "Call nothing that may sleep while holding a spinlock, in an interrupt, or inside an RCU read section"
error_class = "Calling a function that may sleep, such as kmalloc with GFP_KERNEL, mutex_lock, msleep or copy_to_user, in a context that must not sleep, which builds without a warning and on a production kernel deadlocks or corrupts the scheduler only when the call actually blocks"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), at docs.kernel.org; include/linux/kernel.h and lib/Kconfig.debug in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23"
status = { kind = "partial", by = "lint:sleep_in_atomic.cocci + pack-test:debug kernel in a VM", uncovered = "whether a call that sleeps in another function runs on a path no test reached", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. A module that holds a spinlock across kmalloc(GFP_KERNEL), mutex_lock, msleep and copy_to_user built against 6.8.0-155-generic with W=1 and no warning at all. That kernel's .config has CONFIG_DEBUG_ATOMIC_SLEEP unset, and its kernel.h then defines might_sleep() as might_resched() alone, so the check that names the bug is compiled out."
+++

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
