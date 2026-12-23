+++
tag = "R:exit-waits-for-everything-init-started"
title = "Module exit stops and waits for every timer, work item, thread and RCU callback before freeing what they use"
error_class = "Freeing data or returning from module exit while a timer, a work item, a kernel thread, an RCU callback or an open file can still run module code, so that the code runs after the module's memory is gone and the kernel oopses some time after the unload"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/RCU/rcubarrier.rst and Documentation/driver-api/basics.rst (the timer_delete_sync and timer_shutdown_sync kernel-doc) at docs.kernel.org; include/linux/timer.h and include/linux/fs.h in Ubuntu linux-headers-6.8.0-155-generic -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23: a timer deleted without waiting gave a KASAN use-after-free, a missing rcu_barrier an oops and a panic, and both waiting forms were clean"
status = { kind = "partial", by = "pack-detector:module-gate.sh timer + pack-test:debug kernel in a VM", uncovered = "whether the stop that exit calls waits for the same timer or work, in the right order", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. From rcubarrier.rst: synchronize_rcu waits for a grace period but not for the callbacks queued by call_rcu, so a module that frees on unload after synchronize_rcu alone can still have its callbacks run in freed memory; rcu_barrier waits for them. The 6.8 timer.h provides timer_shutdown_sync, which deletes a timer and refuses to let it be armed again."
+++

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
