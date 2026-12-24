// [R:an-ioctl-struct-is-the-same-for-32-bit] a driver with an ioctl and no way in for a 32-bit program.
virtual report
@ok@ identifier s; expression f; position p; @@
(
 struct file_operations s@p = { ..., .compat_ioctl = f, ... };
|
 struct proc_ops s@p = { ..., .proc_compat_ioctl = f, ... };
)
@r@ identifier s; expression f; position p != ok.p; @@
(
 struct file_operations s@p = { ..., .unlocked_ioctl = f, ... };
|
 struct proc_ops s@p = { ..., .proc_ioctl = f, ... };
)
@script:python depends on report@ p << r.p; s << r.s; @@
coccilib.report.print_report(p[0], "compat-ioctl: %s has an ioctl and no compat_ioctl, so a 32-bit program gets ENOTTY" % s)
