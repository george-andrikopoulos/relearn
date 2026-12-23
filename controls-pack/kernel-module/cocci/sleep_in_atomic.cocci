// [R:nothing-sleeps-in-atomic-context] a sleeping call written between a spin_lock and its unlock, or in a handler.
virtual report
@r exists@
expression l; position p;
@@
(
 \(spin_lock\|spin_lock_bh\|spin_lock_irq\|raw_spin_lock\)(l);
|
 \(spin_lock_irqsave\|raw_spin_lock_irqsave\)(l, ...);
|
 rcu_read_lock();
)
... when != \(spin_unlock\|spin_unlock_bh\|spin_unlock_irq\|raw_spin_unlock\)(l)
    when != \(spin_unlock_irqrestore\|raw_spin_unlock_irqrestore\)(l, ...)
    when != rcu_read_unlock()
(
 \(kmalloc@p\|kzalloc@p\|kcalloc@p\|kmalloc_array@p\)(..., GFP_KERNEL)
|
 \(msleep@p\|usleep_range@p\|mutex_lock@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|vzalloc@p\|flush_work@p\|cancel_work_sync@p\|kthread_stop@p\|synchronize_rcu@p\|schedule@p\)(...)
)
@h@
typedef irqreturn_t; identifier f, i, d; position p;
@@
irqreturn_t f(int i, void *d) { <+...
(
 \(kmalloc@p\|kzalloc@p\|kcalloc@p\|kmalloc_array@p\)(..., GFP_KERNEL)
|
 \(msleep@p\|usleep_range@p\|mutex_lock@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|flush_work@p\|cancel_work_sync@p\)(...)
)
...+> }
@script:python depends on report@ p << r.p; @@
coccilib.report.print_report(p[0], "sleep-in-atomic: may sleep while a spinlock or an RCU read lock is held")
@script:python depends on report@ p << h.p; f << h.f; @@
coccilib.report.print_report(p[0], "sleep-in-atomic: may sleep, and %s has the signature of an interrupt handler; a threaded handler may" % f)
