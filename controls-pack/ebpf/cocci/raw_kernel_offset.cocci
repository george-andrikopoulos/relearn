// [R:a-kernel-field-is-read-through-core] kernel memory read at an offset written in the source.
virtual report
@r@
type T; expression b; constant c; position p;
@@
\(bpf_probe_read_kernel@p\|bpf_probe_read@p\)(..., \((T *)b + c\|b + c\|(void *)((T *)b + c)\))
@d@
type T, U; expression b; constant c; position p;
@@
*(T *)@p((U *)b + c)
@script:python depends on report@
p << r.p;
@@
coccilib.report.print_report(p[0], "raw-offset: this offset is one kernel's; use BPF_CORE_READ")
@script:python depends on report@
p << d.p;
@@
coccilib.report.print_report(p[0], "raw-offset: this offset is one kernel's; use BPF_CORE_READ")
