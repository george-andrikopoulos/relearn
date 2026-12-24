// [R:a-bpf-record-is-defined-once] a struct on the BPF stack that leaves the program before all of it was set: the bytes
// nobody wrote, padding too, are kernel memory in an event and a different key in a map.
virtual report
@r exists@
identifier T, x; position p, q; expression e;
identifier out;
@@
struct T x@p;
... when != x = e
    when != \(memset\|__builtin_memset\|__bpf_memzero\|bpf_memset\|memcpy\|__builtin_memcpy\)(&x, ...)
    when != bpf_probe_read_kernel(&x, ...)
    when != bpf_probe_read_user(&x, ...)
    when != bpf_probe_read(&x, ...)
    when != bpf_map_pop_elem(..., &x, ...)
    when != bpf_core_read(&x, ...)
out@q(..., &x, ...)
@script:python depends on report@
p << r.p; x << r.x; q << r.q; o << r.out;
@@
if str(o).endswith(("perf_event_output", "ringbuf_output", "map_update_elem", "map_lookup_elem", "map_push_elem", "output_event")):
    coccilib.report.print_report(p[0], "record-unset: %s goes out on line %s and may hold bytes that nobody set: struct %s = {}, or memset when it has padding" % (x, q[0].line, x))
