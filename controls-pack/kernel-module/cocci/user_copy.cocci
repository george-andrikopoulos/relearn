// [R:a-user-pointer-is-copied-once-and-checked] what sparse and smatch do not say.
virtual report
// the count of bytes not copied, returned as if it were an errno: directly, after a test, or with no test at all
@c@ position p; expression a, b, n; @@
return \(copy_from_user@p\|copy_to_user@p\|__copy_from_user@p\|__copy_to_user@p\)(a, b, n);
@v1 exists@ position p; local idexpression r; expression a, b, n, e1, e2; @@
r = \(copy_from_user@p\|copy_to_user@p\|__copy_from_user@p\|__copy_to_user@p\)(a, b, n);
... when != r = e1
if (\(r\|r != 0\|r > 0\)) { ... when != r = e2
  return r; }
@v exists@ position p; local idexpression r; expression a, b, n, e1, e2, e3, x, y; identifier l; @@
r = \(copy_from_user@p\|copy_to_user@p\|__copy_from_user@p\|__copy_to_user@p\)(a, b, n);
... when != r = e1
(
if (\(r\|r != 0\|r > 0\)) \(goto l;\|break;\)
|
if (\(r\|r != 0\|r > 0\))
{ ... when != r = e2
  \(goto l;\|break;\)
}
)
... when any
    when != r = e3
\(return r;\|return x ? r : y;\)
@w exists@ position p; local idexpression r; expression a, b, n, e; statement S1, S2; @@
r = \(copy_from_user@p\|copy_to_user@p\|__copy_from_user@p\|__copy_to_user@p\)(a, b, n);
... when != r = e
    when != if (<+...r...+>) S1 else S2
return r;
@wd exists@ position p; type T; identifier r; expression a, b, n, e; statement S1, S2; @@
T r = \(copy_from_user@p\|copy_to_user@p\|__copy_from_user@p\|__copy_to_user@p\)(a, b, n);
... when != r = e
    when != if (<+...r...+>) S1 else S2
return r;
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
@script:python depends on report@ p << v.p; r << v.r; @@
coccilib.report.print_report(p[0], "user-copy: %s is the count of bytes not copied, and it is returned; return -EFAULT" % r)
@script:python depends on report@ p << v1.p; r << v1.r; @@
coccilib.report.print_report(p[0], "user-copy: %s is the count of bytes not copied, and it is returned; return -EFAULT" % r)
@script:python depends on report@ p << w.p; r << w.r; @@
coccilib.report.print_report(p[0], "user-copy: %s is the count of bytes not copied, returned with no test; return -EFAULT" % r)
@script:python depends on report@ p << wd.p; r << wd.r; @@
coccilib.report.print_report(p[0], "user-copy: %s is the count of bytes not copied, returned with no test; return -EFAULT" % r)
@script:python depends on report@ p << d.p; @@
coccilib.report.print_report(p[0], "user-copy: dereferences the ioctl argument; copy it with copy_from_user")
@script:python depends on report@ p << t.p; f << t.fld; @@
coccilib.report.print_report(p[0], "user-copy: %s was already read from user space; another thread can change it between the two" % f)
