+++
tag = "R:a-spinlock-disables-every-context-that-takes-it"
title = "Take a lock shared with an interrupt or a softirq with the variant that disables that context"
error_class = "Taking a spinlock with plain spin_lock in process context when an interrupt handler or a softirq on the same CPU also takes it, so that the handler interrupts the holder and spins forever on a lock that cannot be released"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), Locking Between User Context and Softirqs, Hard IRQ Context, and the minimum-requirements table, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; each wrong form reported by lockdep, and the _bh and irqsave forms clean, on a 7.0.14 debug kernel in a virtual machine, 2026-12-23"
status = { kind = "partial", by = "type:irq_lock.h + lint:irq_shared_lock.cocci", uncovered = "whether a lock's type names every context that takes it, across files", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. Taken from the kernel's locking guide: a lock shared with a hard interrupt needs spin_lock_irqsave or spin_lock_irq, one shared with a softirq, tasklet or timer needs spin_lock_bh, and process context alone takes a mutex."
+++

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
