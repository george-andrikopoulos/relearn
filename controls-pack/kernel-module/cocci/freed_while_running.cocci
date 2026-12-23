// [R:exit-waits-for-everything-init-started] a cancel that does not wait, and then a free.
virtual report
@r exists@
expression t, x; position p;
@@
\(timer_delete@p\|del_timer@p\|cancel_work@p\|cancel_delayed_work@p\)(t)
... when != \(timer_delete_sync\|timer_shutdown_sync\|del_timer_sync\|cancel_work_sync\|cancel_delayed_work_sync\|flush_work\)(t)
\(kfree\|kvfree\|vfree\)(x)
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
@script:python depends on report && !o@ p << f.p; s << f.s; @@
coccilib.report.print_report(p[0], "freed-while-running: %s has no .owner = THIS_MODULE; the module can be unloaded under an open file" % s)
