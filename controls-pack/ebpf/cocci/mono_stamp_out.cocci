// [R:a-bpf-timestamp-names-its-clock] a monotonic stamp put into a record for user space under a name that hides its clock.
// The name tests are in Python, because "|" in a SmPL regular expression depends on how spatch was built.
virtual report
@r exists@ expression e; identifier f; identifier res =~ "reserve"; identifier sub =~ "submit"; position p; @@
e = \(res\|bpf_map_lookup_elem\)(...)
...
(
 e->f@p = bpf_ktime_get_ns()
|
 e->f@p = bpf_ktime_get_ns() / ...
)
... when any
\(sub\|bpf_perf_event_output\)(...)
@v exists@ expression e; identifier t; identifier f; position p; @@
t = bpf_ktime_get_ns()
... when != t = ...
e->f@p = t
... when any
\(bpf_ringbuf_submit\)(e, ...)
@s exists@ identifier e; identifier f; position p; @@
e.f@p = bpf_ktime_get_ns()
... when any
\(bpf_perf_event_output(..., &e, ...)\|bpf_ringbuf_output(..., &e, ...)\)
@b@ expression e; identifier f; position p; @@
(
 e->f@p + bpf_ktime_get_ns()
|
 e.f@p + bpf_ktime_get_ns()
|
 bpf_ktime_get_ns() + e->f@p
|
 bpf_ktime_get_ns() + e.f@p
)
@script:python depends on report@ p << r.p; f << r.f; @@
import re
if not re.search("mono|dur|delta|elapsed", f): coccilib.report.print_report(p[0], "mono-stamp-out: %s is CLOCK_MONOTONIC, which stops in suspend; stamp with bpf_ktime_get_boot_ns, or name it mono_ns" % f)
@script:python depends on report@ p << v.p; f << v.f; @@
import re
if not re.search("mono|dur|delta|elapsed", f): coccilib.report.print_report(p[0], "mono-stamp-out: %s is CLOCK_MONOTONIC, which stops in suspend; stamp with bpf_ktime_get_boot_ns, or name it mono_ns" % f)
@script:python depends on report@ p << s.p; f << s.f; @@
import re
if not re.search("mono|dur|delta|elapsed", f): coccilib.report.print_report(p[0], "mono-stamp-out: %s is CLOCK_MONOTONIC, which stops in suspend; stamp with bpf_ktime_get_boot_ns, or name it mono_ns" % f)
@script:python depends on report@ p << b.p; f << b.f; @@
import re
if re.search("boot|epoch|wall", f): coccilib.report.print_report(p[0], "mono-stamp-out: CLOCK_MONOTONIC is added to %s, and it stops in suspend; add bpf_ktime_get_boot_ns" % f)
