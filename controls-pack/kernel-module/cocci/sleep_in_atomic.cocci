// [R:nothing-sleeps-in-atomic-context] a sleeping call under a spinlock or an RCU read lock, in an interrupt handler, or in a
// timer, tasklet or RCU callback: written there, or in a function of the same file that is called there.
virtual report
@initialize:python@ @@
sleepy, told = {}, set()
def once(p, m):
    if (p.file, p.line) not in told:
        told.add((p.file, p.line)); coccilib.report.print_report(p, "sleep-in-atomic: " + m)
@reg@ identifier t; expression e, x; @@
\(timer_setup(e, t, x)\|tasklet_setup(e, t)\|tasklet_init(e, t, x)\|call_rcu(e, t)\)
@held exists@
symbol spinlock, spinlock_irq, spinlock_irqsave, spinlock_bh, raw_spinlock, raw_spinlock_irqsave, rcu;
expression l, k, m, n; identifier a; position p;
@@
(
 \(spin_lock\|spin_lock_bh\|spin_lock_irq\|raw_spin_lock\|raw_spin_lock_irq\|read_lock\|read_lock_bh\|write_lock\|write_lock_bh\|write_lock_irq\)(l);
|
 \(spin_lock_irqsave\|raw_spin_lock_irqsave\|write_lock_irqsave\|read_lock_irqsave\)(l, ...);
|
 rcu_read_lock();
|
 guard(\(spinlock\|spinlock_irq\|spinlock_irqsave\|spinlock_bh\|raw_spinlock\|raw_spinlock_irqsave\|rcu\))(...);
)
... when != \(spin_unlock\|spin_unlock_bh\|spin_unlock_irq\|raw_spin_unlock\|raw_spin_unlock_irq\|read_unlock\|read_unlock_bh\|write_unlock\|write_unlock_bh\|write_unlock_irq\)(l)
    when != \(spin_unlock_irqrestore\|raw_spin_unlock_irqrestore\|write_unlock_irqrestore\|read_unlock_irqrestore\)(l, ...)
    when != rcu_read_unlock()
(
 a@p(..., \(GFP_KERNEL\|GFP_KERNEL|k\|GFP_NOFS\|GFP_NOIO\), ...)
|
 \(kmalloc_obj@p\|kzalloc_obj@p\|kvmalloc_obj@p\|kvzalloc_obj@p\)(k)
|
 \(kmalloc_objs@p\|kzalloc_objs@p\|kvmalloc_objs@p\|kvzalloc_objs@p\)(k, m)
|
 \(kmalloc_flex@p\|kzalloc_flex@p\|kvmalloc_flex@p\|kvzalloc_flex@p\)(k, m, n)
|
 \(msleep@p\|ssleep@p\|fsleep@p\|usleep_range@p\|msleep_interruptible@p\|schedule_timeout_interruptible@p\|schedule_timeout_uninterruptible@p\|schedule@p\|cond_resched@p\|mutex_lock@p\|mutex_lock_interruptible@p\|down@p\|down_read@p\|down_write@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|vzalloc@p\|wait_for_completion@p\|wait_for_completion_timeout@p\|flush_work@p\|flush_workqueue@p\|flush_delayed_work@p\|cancel_work_sync@p\|cancel_delayed_work_sync@p\|destroy_workqueue@p\|kthread_stop@p\|synchronize_rcu@p\|synchronize_net@p\|free_irq@p\|request_firmware@p\)(...)
)
@h exists@
typedef irqreturn_t; identifier hd, i, d, a; expression k, m, n; position p;
@@
irqreturn_t hd(int i, void *d) {
...
(
 a@p(..., \(GFP_KERNEL\|GFP_KERNEL|k\|GFP_NOFS\|GFP_NOIO\), ...)
|
 \(kmalloc_obj@p\|kzalloc_obj@p\|kvmalloc_obj@p\|kvzalloc_obj@p\)(k)
|
 \(kmalloc_objs@p\|kzalloc_objs@p\|kvmalloc_objs@p\|kvzalloc_objs@p\)(k, m)
|
 \(kmalloc_flex@p\|kzalloc_flex@p\|kvmalloc_flex@p\|kvzalloc_flex@p\)(k, m, n)
|
 \(msleep@p\|ssleep@p\|fsleep@p\|usleep_range@p\|msleep_interruptible@p\|schedule_timeout_interruptible@p\|schedule_timeout_uninterruptible@p\|schedule@p\|cond_resched@p\|mutex_lock@p\|mutex_lock_interruptible@p\|down@p\|down_read@p\|down_write@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|vzalloc@p\|wait_for_completion@p\|wait_for_completion_timeout@p\|flush_work@p\|flush_workqueue@p\|flush_delayed_work@p\|cancel_work_sync@p\|cancel_delayed_work_sync@p\|destroy_workqueue@p\|kthread_stop@p\|synchronize_rcu@p\|synchronize_net@p\|free_irq@p\|request_firmware@p\)(...)
)
... when any
}
@cb exists@
identifier reg.t; identifier a; expression k, m, n; position p;
@@
t(...) {
...
(
 a@p(..., \(GFP_KERNEL\|GFP_KERNEL|k\|GFP_NOFS\|GFP_NOIO\), ...)
|
 \(kmalloc_obj@p\|kzalloc_obj@p\|kvmalloc_obj@p\|kvzalloc_obj@p\)(k)
|
 \(kmalloc_objs@p\|kzalloc_objs@p\|kvmalloc_objs@p\|kvzalloc_objs@p\)(k, m)
|
 \(kmalloc_flex@p\|kzalloc_flex@p\|kvmalloc_flex@p\|kvzalloc_flex@p\)(k, m, n)
|
 \(msleep@p\|ssleep@p\|fsleep@p\|usleep_range@p\|msleep_interruptible@p\|schedule_timeout_interruptible@p\|schedule_timeout_uninterruptible@p\|schedule@p\|cond_resched@p\|mutex_lock@p\|mutex_lock_interruptible@p\|down@p\|down_read@p\|down_write@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|vzalloc@p\|wait_for_completion@p\|wait_for_completion_timeout@p\|flush_work@p\|flush_workqueue@p\|flush_delayed_work@p\|cancel_work_sync@p\|cancel_delayed_work_sync@p\|destroy_workqueue@p\|kthread_stop@p\|synchronize_rcu@p\|synchronize_net@p\|free_irq@p\|request_firmware@p\)(...)
)
... when any
}
@own exists@
identifier fn, a; expression k, m, n; position p;
@@
fn(...) {
... when != \(spin_unlock\|spin_unlock_bh\|spin_unlock_irq\|raw_spin_unlock\|read_unlock\|write_unlock\|write_unlock_bh\)(...)
    when != \(spin_unlock_irqrestore\|raw_spin_unlock_irqrestore\|write_unlock_irqrestore\)(...)
    when != rcu_read_unlock()
(
 a@p(..., \(GFP_KERNEL\|GFP_KERNEL|k\|GFP_NOFS\|GFP_NOIO\), ...)
|
 \(kmalloc_obj@p\|kzalloc_obj@p\|kvmalloc_obj@p\|kvzalloc_obj@p\)(k)
|
 \(kmalloc_objs@p\|kzalloc_objs@p\|kvmalloc_objs@p\|kvzalloc_objs@p\)(k, m)
|
 \(kmalloc_flex@p\|kzalloc_flex@p\|kvmalloc_flex@p\|kvzalloc_flex@p\)(k, m, n)
|
 \(msleep@p\|ssleep@p\|fsleep@p\|usleep_range@p\|msleep_interruptible@p\|schedule_timeout_interruptible@p\|schedule_timeout_uninterruptible@p\|schedule@p\|cond_resched@p\|mutex_lock@p\|mutex_lock_interruptible@p\|down@p\|down_read@p\|down_write@p\|copy_to_user@p\|copy_from_user@p\|vmalloc@p\|vzalloc@p\|wait_for_completion@p\|wait_for_completion_timeout@p\|flush_work@p\|flush_workqueue@p\|flush_delayed_work@p\|cancel_work_sync@p\|cancel_delayed_work_sync@p\|destroy_workqueue@p\|kthread_stop@p\|synchronize_rcu@p\|synchronize_net@p\|free_irq@p\|request_firmware@p\)(...)
)
... when any
}
@script:python@ fn << own.fn; p << own.p; @@
sleepy.setdefault(str(fn), p[0].line)
@far exists@
symbol spinlock, spinlock_irq, spinlock_irqsave, spinlock_bh, raw_spinlock, raw_spinlock_irqsave, rcu;
expression l; identifier own.fn; position p;
@@
(
 \(spin_lock\|spin_lock_bh\|spin_lock_irq\|raw_spin_lock\|raw_spin_lock_irq\|read_lock\|read_lock_bh\|write_lock\|write_lock_bh\|write_lock_irq\)(l);
|
 \(spin_lock_irqsave\|raw_spin_lock_irqsave\|write_lock_irqsave\|read_lock_irqsave\)(l, ...);
|
 rcu_read_lock();
|
 guard(\(spinlock\|spinlock_irq\|spinlock_irqsave\|spinlock_bh\|raw_spinlock\|raw_spinlock_irqsave\|rcu\))(...);
)
... when != \(spin_unlock\|spin_unlock_bh\|spin_unlock_irq\|raw_spin_unlock\|raw_spin_unlock_irq\|read_unlock\|read_unlock_bh\|write_unlock\|write_unlock_bh\|write_unlock_irq\)(l)
    when != \(spin_unlock_irqrestore\|raw_spin_unlock_irqrestore\|write_unlock_irqrestore\|read_unlock_irqrestore\)(l, ...)
    when != rcu_read_unlock()
 fn@p(...)
@farcb exists@
identifier reg.t; identifier own.fn; position p;
@@
t(...) { <+... fn@p(...) ...+> }
@script:python depends on report@ p << held.p; @@
once(p[0], "may sleep while a spinlock or an RCU read lock is held")
@script:python depends on report@ p << h.p; hd << h.hd; @@
once(p[0], "may sleep, and %s has the signature of an interrupt handler; a threaded handler may" % hd)
@script:python depends on report@ p << cb.p; who << reg.t; @@
once(p[0], "may sleep, and %s runs as a timer, a tasklet or an RCU callback" % who)
@script:python depends on report@ p << far.p; via << own.fn; @@
once(p[0], "%s may sleep (line %s), and a spinlock or an RCU read lock is held here" % (via, sleepy[str(via)]))
@script:python depends on report@ p << farcb.p; who << reg.t; via << own.fn; @@
once(p[0], "%s may sleep (line %s), and %s runs as a timer, a tasklet or an RCU callback" % (via, sleepy[str(via)], who))
