// [R:a-dropped-event-is-counted] the buffer was full and the program leaves without counting it.
// spatch -D report --very-quiet --macro-file macros.h --cocci-file drop_uncounted.cocci FILE
virtual report
@r exists@
expression e; position p;
@@
e = \(bpf_ringbuf_reserve\|reserve_buf\|event_ringbuf_reserve\)(...)
... when != e
if@p (\(!e\|e == NULL\)) return ...;

@l@
expression a, b, c; position p;
@@
perf_buffer__new@p(a, b, c, NULL, ...)

@script:python depends on report@
p << r.p;
@@
coccilib.report.print_report(p[0], "drop-uncounted: the buffer refused this event and nothing counts it")
@script:python depends on report@
p << l.p;
@@
coccilib.report.print_report(p[0], "drop-uncounted: perf_buffer__new with a NULL callback; lost samples are reported only to lost_cb")
