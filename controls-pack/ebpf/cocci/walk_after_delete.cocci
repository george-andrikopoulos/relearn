// [R:a-map-walk-is-not-a-snapshot] the next key is asked for with a key that was just deleted.
virtual report
@same exists@ expression m, x; idexpression k; position p; @@
\(bpf_map_delete_elem\|bpf_map__delete_elem\|bpf_map_lookup_and_delete_elem\)(m, &k, ...)
... when != k = x
    when != memcpy(&k, ...)
\(bpf_map_get_next_key@p\|bpf_map__get_next_key@p\)(m, &k, ...)
@pointer exists@ expression m, x; idexpression *k; position p; @@
\(bpf_map_delete_elem\|bpf_map__delete_elem\|bpf_map_lookup_and_delete_elem\)(m, k, ...)
... when != k = x
    when != *k = x
    when != memcpy(k, ...)
\(bpf_map_get_next_key@p\|bpf_map__get_next_key@p\)(m, k, ...)
@moved exists@ expression m; expression k, n; position p; @@
\(bpf_map_delete_elem\|bpf_map__delete_elem\|bpf_map_lookup_and_delete_elem\)(m, &n, ...)
... when != bpf_map_get_next_key(...)
(
 k = n;
|
 memcpy(&k, &n, ...);
)
... when != k = ...
\(bpf_map_get_next_key@p\|bpf_map__get_next_key@p\)(m, &k, ...)
@script:python depends on report@ p << same.p; @@
coccilib.report.print_report(p[0], "walk-after-delete: the key was deleted before its successor was asked for, so the walk starts again")
@script:python depends on report@ p << pointer.p; @@
coccilib.report.print_report(p[0], "walk-after-delete: the key was deleted before its successor was asked for, so the walk starts again")
@script:python depends on report@ p << moved.p; @@
coccilib.report.print_report(p[0], "walk-after-delete: the key was deleted before its successor was asked for, so the walk starts again")
