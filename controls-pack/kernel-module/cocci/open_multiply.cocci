// [R:an-allocation-from-a-count-uses-the-checked-helpers] a product of two run-time numbers as an allocation size,
// in the call or on a line before it. For trees where alloc_checked.h cannot be included.
virtual report
@r@
expression a, b, g; constant c; position p;
@@
(
\(kmalloc\|kzalloc\|kvmalloc\|kvzalloc\|vmalloc\|vzalloc\)(c * b, ...)
|
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\)(a * b, g)
|
\(vmalloc@p\|vzalloc@p\)(a * b)
)
@e@
local idexpression n; expression a, b; constant c; position p;
@@
(
 n = c * b
|
 n = a * b
)
... when != n = ...
\(kmalloc@p\|kzalloc@p\|kvmalloc@p\|kvzalloc@p\|vmalloc@p\|vzalloc@p\)(n, ...)
@script:python depends on report@ p << r.p; @@
coccilib.report.print_report(p[0], "open-multiply: use kmalloc_objs, kmalloc_array or struct_size")
@script:python depends on report@ p << e.p; @@
coccilib.report.print_report(p[0], "open-multiply: the size was multiplied on an earlier line; use kmalloc_objs, kmalloc_array or size_mul")
