// [R:a-skeleton-is-configured-before-load] skel->rodata written after the load. Run it on the loader.
virtual report
@r exists@
identifier load =~ "_load$"; expression s, s2, e; identifier f; position p;
@@
(
 load(s)
|
 s = load(...)
)
... when != s = s2
 s->rodata->f@p = e
@script:python depends on report@
p << r.p; f << r.f;
@@
coccilib.report.print_report(p[0], "late-rodata: %s is written after the load; the verifier has already read it" % f)
