// [R:an-allocation-from-a-count-uses-the-checked-helpers] a product with a run-time count as an allocation size, in the
// call or on a line before it. For trees where alloc_checked.h cannot be included. Coccinelle's `constant` matches a
// sizeof too, so a sizeof is matched first: sizeof(x) * 8 cannot wrap, sizeof(x) * n can.
virtual report
@r@
expression a, b, g, d; type T; constant c; position p;
@@
(
\(kmalloc\|kzalloc\|kvmalloc\|kvzalloc\|vmalloc\|vzalloc\)(\(sizeof(T) * c\|sizeof(a) * c\), ...)
|
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\)(\(sizeof(T) * b\|sizeof(a) * b\|sizeof(T) * b + d\|sizeof(a) * b + d\), g)
|
\(vmalloc@p\|vzalloc@p\)(\(sizeof(T) * b\|sizeof(a) * b\|sizeof(T) * b + d\|sizeof(a) * b + d\))
|
\(devm_kmalloc\|devm_kzalloc\)(d, \(sizeof(T) * c\|sizeof(a) * c\), ...)
|
\(devm_kmalloc@p\|devm_kzalloc@p\)(d, \(sizeof(T) * b\|sizeof(a) * b\), g)
|
\(memdup_user\|vmemdup_user\)(d, \(sizeof(T) * c\|sizeof(a) * c\))
|
\(memdup_user@p\|vmemdup_user@p\)(d, \(sizeof(T) * b\|sizeof(a) * b\))
|
\(kmalloc\|kzalloc\|kvmalloc\|kvzalloc\|vmalloc\|vzalloc\)(c * b, ...)
|
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\)(a * b, g)
|
\(vmalloc@p\|vzalloc@p\)(a * b)
|
\(devm_kmalloc\|devm_kzalloc\)(d, c * b, ...)
|
\(devm_kmalloc@p\|devm_kzalloc@p\)(d, a * b, g)
)
@e@
local idexpression n; expression a, b, d; type T; constant c; position p;
@@
(
 n = \(sizeof(T) * c\|sizeof(a) * c\);
|
 n = \(sizeof(T) * b\|sizeof(a) * b\);
|
 n = c * b;
|
 n = a * b;
)
... when != n = ...
    when != n > ...
    when != n >= ...
    when != n < ...
(
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\|vmalloc@p\|vzalloc@p\)(n, ...)
|
\(devm_kmalloc@p\|devm_kzalloc@p\|memdup_user@p\|vmemdup_user@p\)(d, n, ...)
)
@i@
identifier n; typedef u32, u16; type T, N; expression a, b, d; constant c; position p;
@@
(
 N n = \(sizeof(T) * c\|sizeof(a) * c\);
|
 N n = \(sizeof(T) * b\|sizeof(a) * b\);
|
 N n = c * b;
|
 N n = a * b;
)
... when != n = ...
    when != n > ...
    when != n >= ...
    when != n < ...
(
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\|vmalloc@p\|vzalloc@p\)(n, ...)
|
\(devm_kmalloc@p\|devm_kzalloc@p\|memdup_user@p\|vmemdup_user@p\)(d, n, ...)
)
@script:python depends on report@ p << r.p; @@
coccilib.report.print_report(p[0], "open-multiply: use kmalloc_objs, kmalloc_array or struct_size")
@script:python depends on report@ p << e.p; @@
coccilib.report.print_report(p[0], "open-multiply: the size was multiplied on an earlier line; use kmalloc_objs, kmalloc_array or size_mul")
@script:python depends on report@ p << i.p; @@
coccilib.report.print_report(p[0], "open-multiply: the size was multiplied on an earlier line; use kmalloc_objs, kmalloc_array or size_mul")
