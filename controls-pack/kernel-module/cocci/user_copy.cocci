// [R:a-user-pointer-is-copied-once-and-checked] what sparse and smatch do not say.
virtual report
// the count of bytes not copied, returned as if it were an errno
@c@ position p; expression a, b, n; @@
return \(copy_from_user@p\|copy_to_user@p\)(a, b, n);
// an ioctl's unsigned long, cast and dereferenced: sparse sees no user pointer here
@ops@ identifier s, f; @@
struct file_operations s = { ..., .unlocked_ioctl = f, ... };
@d@ identifier ops.f, fp, cmd, arg; type T; identifier e; position p; @@
f(struct file *fp, unsigned int cmd, unsigned long arg) { <+... \(*@p(T *)arg\|((T *)arg)->@p e\) ...+> }
// one user field read twice, the second time inside a whole-struct copy whose copy of it is then used
@t exists@ expression u, n, h; identifier fld; position p; @@
get_user(n, &u->fld)
... when != u = ...
copy_from_user@p(&h, u, ...)
... when != h.fld = ...
h.fld
@script:python depends on report@ p << c.p; @@
coccilib.report.print_report(p[0], "user-copy: returns the count of bytes not copied; return -EFAULT")
@script:python depends on report@ p << d.p; @@
coccilib.report.print_report(p[0], "user-copy: dereferences the ioctl argument; copy it with copy_from_user")
@script:python depends on report@ p << t.p; f << t.fld; @@
coccilib.report.print_report(p[0], "user-copy: %s was already read from user space; another thread can change it between the two" % f)
