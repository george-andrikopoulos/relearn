// [R:an-error-pointer-is-tested-with-is-err] a function that fails with ERR_PTR, tested against NULL. Extend the list with your own.
virtual report
@r exists@
expression x; statement S; position p;
@@
x = \(class_create\|debugfs_create_dir\|kthread_run\|kthread_create\|device_create\|memdup_user\|clk_get\|devm_clk_get\|platform_device_register_simple\|filp_open\)(...);
... when != IS_ERR(x)
    when != IS_ERR_OR_NULL(x)
(
if@p (x == NULL) S
|
if@p (!x) S
)
@script:python depends on report@
p << r.p; x << r.x;
@@
coccilib.report.print_report(p[0], "err-ptr: %s is ERR_PTR on failure, never NULL: use IS_ERR" % x)
