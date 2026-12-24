// [R:a-bpf-record-is-defined-once] a map value read after its entry was deleted: the slot may hold another key.
// Projects wrap the helpers (map_lookup_elem in Cilium and Tetragon), so the names are matched by their end.
virtual report
@d exists@
local idexpression v; identifier f; expression m, k, k2; position p;
identifier look =~ "map_lookup_elem$"; identifier del =~ "map_delete_elem$";
@@
v = look(m, k)
... when any
del(m, k2)
... when any
    when != v = look(...)
(
 v@p->f
|
 *v@p
)
@i exists@
identifier v, f, look =~ "map_lookup_elem$"; identifier del =~ "map_delete_elem$"; type T; expression m, k, k2; position p;
@@
T v = look(m, k);
... when any
del(m, k2)
... when any
    when != v = ...
(
 v@p->f
|
 *v@p
)
@script:python depends on report@
p << d.p; m << d.m;
@@
coccilib.report.print_report(p[0], "value-after-delete: %s may already hold another key in this slot" % m)
@script:python depends on report@
p << i.p; m << i.m;
@@
coccilib.report.print_report(p[0], "value-after-delete: %s may already hold another key in this slot" % m)
