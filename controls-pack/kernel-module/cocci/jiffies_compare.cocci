// [R:jiffies-are-compared-with-time-after] two times compared as numbers, and 0 as a time that never was. ddi_get_lbolt() is the jiffies of OpenZFS.
// `jiffies - start > age` is right and is not reported: the unsigned difference survives the wrap.
virtual report
@plain@ symbol jiffies; expression e; position p; @@
\(jiffies@p < e\|jiffies@p <= e\|jiffies@p > e\|jiffies@p >= e\|e <@p jiffies\|e <=@p jiffies\|e >@p jiffies\|e >=@p jiffies\)
@lbolt@ expression e; position p; @@
(
 ddi_get_lbolt@p() < e
|
 ddi_get_lbolt@p() <= e
|
 ddi_get_lbolt@p() > e
|
 ddi_get_lbolt@p() >= e
)
@held exists@ symbol jiffies; idexpression x; expression e, d; position p; @@
\(x = jiffies + d\|x = jiffies\)
... when != x = e
\(x <@p d\|x <=@p d\|x >@p d\|x >=@p d\)
@stored@ symbol jiffies; expression o, d; identifier f; @@
\(o->f = jiffies\|o->f = jiffies + d\|o.f = jiffies\|o.f = jiffies + d\)
@stfield@ expression a, e; identifier stored.f; position p; @@
\(a->f <@p e\|a->f <=@p e\|a->f >@p e\|a->f >=@p e\|a.f <@p e\|a.f <=@p e\|a.f >@p e\|a.f >=@p e\)
@tested@ expression a, b; identifier stored.f; @@
\(!a->f\|a->f == 0\|a->f != 0\|a->f && b\|!a.f\|a.f && b\)
@zero depends on !tested@ expression a; identifier stored.f; position p; @@
\(a->f =@p 0\|a.f =@p 0\)
@since@ identifier x; type T; position p; @@
static T x@p = 0;
@used@ identifier since.x; expression d, e; @@
\(time_is_after_jiffies(x + d)\|time_is_before_jiffies(x + d)\|time_after(e, x + d)\|time_before(e, x + d)\)
@asked@ identifier since.x; expression b; @@
\(!x\|x == 0\|x != 0\|x && b\)
@branched@ identifier since.x; statement S1, S2; @@
if (x) S1 else S2
@script:python depends on report@ p << plain.p; @@
coccilib.report.print_report(p[0], "jiffies-compare: jiffies compared as a number; use time_after or time_before")
@script:python depends on report@ p << lbolt.p; @@
coccilib.report.print_report(p[0], "jiffies-compare: ddi_get_lbolt() compared as a number; use ddi_time_after or ddi_time_before")
@script:python depends on report@ p << held.p; x << held.x; @@
coccilib.report.print_report(p[0], "jiffies-compare: %s holds jiffies and is compared as a number; use time_after or time_before" % x)
@script:python depends on report@ p << stfield.p; f << stored.f; @@
coccilib.report.print_report(p[0], "jiffies-compare: %s holds jiffies and is compared as a number; use time_after or time_before" % f)
@script:python depends on report@ p << zero.p; f << stored.f; @@
coccilib.report.print_report(p[0], "jiffies-compare: %s holds jiffies, is set to 0 and is never tested for it; 0 is a time like any other" % f)
@script:python depends on report && used && !asked && !branched@ p << since.p; x << since.x; @@
coccilib.report.print_report(p[0], "jiffies-compare: %s starts at 0, which is a time like any other, and is never tested for it" % x)
