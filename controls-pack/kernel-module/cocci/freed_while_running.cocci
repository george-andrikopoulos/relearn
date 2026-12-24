// [R:exit-waits-for-everything-init-started] a cancel that does not wait, then a free or the end of the exit function; a
// timer, a delayed work item or an RCU callback that this file starts and nothing in it waits for. Plain work is left out:
// an item that runs once and frees itself is common, and says the same.
virtual report
@initialize:python@ @@
import re
def text(path):
    s = open(path, errors="replace").read()
    return re.sub(r"/\*.*?\*/|//[^\n]*", "", s, flags=re.S)
ENDS = re.compile(r"(^|_)(remove|exit|disconnect|detach|cleanup|destroy|teardown|uninit|deinit|unbind|free)(_|$)|(remove|exit|cleanup)$")
STOP = re.compile(r"(_sync|flush\w*|shutdown\w*|destroy_workqueue|kthread_\w*stop\w*)\s*\(")
def waited(path, field):
    return any(field in l for l in text(path).split(";") if STOP.search(l))
@r exists@
expression t; position p;
@@
\(timer_delete@p\|del_timer@p\|cancel_work@p\|cancel_delayed_work@p\)(t)
... when != \(timer_delete_sync\|timer_shutdown_sync\|del_timer_sync\|cancel_work_sync\|cancel_delayed_work_sync\|flush_work\|flush_delayed_work\|disable_delayed_work_sync\|disable_work_sync\)(t)
\(kfree\|kvfree\|vfree\|kfree_sensitive\|kmem_cache_free\|free_netdev\|put_device\|usb_put_dev\)(...)
@ends exists@
identifier fn; expression t; position p;
@@
fn(...) {
... when any
\(timer_delete@p\|del_timer@p\|cancel_work@p\|cancel_delayed_work@p\)(t);
... when != \(timer_delete_sync\|timer_shutdown_sync\|del_timer_sync\|cancel_work_sync\|cancel_delayed_work_sync\|flush_work\|flush_delayed_work\|disable_delayed_work_sync\|disable_work_sync\)(t)
    when != \(flush_workqueue\|destroy_workqueue\|flush_scheduled_work\)(...)
}
@n@
expression e, c, g; identifier m; position p;
@@
(
 timer_setup@p(\(&e->m\|&e.m\), c, g)
|
 INIT_DELAYED_WORK@p(\(&e->m\|&e.m\), c)
)
@end@ identifier q; declarer name module_exit, module_driver; @@
\(module_exit(q);\|module_driver(q, ...);\)
@cr depends on end@ expression e, c; position p; @@
call_rcu@p(e, c)
@f@
identifier s; position p;
@@
struct file_operations s@p = { ... };
@o@
identifier f.s; expression e; position f.p;
@@
struct file_operations s@p = { ..., .owner = e, ... };
@script:python depends on report@ p << r.p; @@
coccilib.report.print_report(p[0], "freed-while-running: the callback may still run when this memory is freed; use the _sync form")
@script:python depends on report && !r@ p << ends.p; fn << ends.fn; @@
if ENDS.search(str(fn)):
    coccilib.report.print_report(p[0], "freed-while-running: %s ends and the callback may still run; use the _sync form" % fn)
@script:python depends on report@ p << n.p; m << n.m; @@
if not waited(p[0].file, str(m)):
    coccilib.report.print_report(p[0], "freed-while-running: nothing in this file waits for %s; stop it with the _sync form where the object ends" % m)
@script:python depends on report@ p << cr.p; c << cr.c; @@
if "rcu_barrier" not in text(p[0].file):
    coccilib.report.print_report(p[0], "freed-while-running: %s may run after the module text is gone; call rcu_barrier() in the exit function" % c)
@script:python depends on report && !o@ p << f.p; s << f.s; @@
coccilib.report.print_report(p[0], "freed-while-running: %s has no .owner = THIS_MODULE; the module can be unloaded under an open file" % s)
