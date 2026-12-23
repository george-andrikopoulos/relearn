// [R:a-bpf-record-is-defined-once] a map value read after its entry was deleted: the slot may hold another key.
virtual report
@d exists@
local idexpression v; identifier f; expression m, k, k2; position p;
@@
v = bpf_map_lookup_elem(m, k)
... when any
bpf_map_delete_elem(m, k2)
... when any
    when != v = bpf_map_lookup_elem(...)
(
 v@p->f
|
 *v@p
)
@script:python depends on report@
p << d.p; m << d.m;
@@
coccilib.report.print_report(p[0], "value-after-delete: %s may already hold another key in this slot" % m)
