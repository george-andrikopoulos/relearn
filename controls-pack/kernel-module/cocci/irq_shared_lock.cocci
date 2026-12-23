// [R:a-spinlock-disables-every-context-that-takes-it] a lock that a handler in this file takes, taken with
// plain spin_lock() (or with _bh, when the handler is a hard interrupt) outside a handler.
virtual report
@initialize:python@ @@
hard, soft = set(), set()   # one softirq handler does not interrupt another on its CPU, nor one hard handler another
@hard1@ typedef irqreturn_t; identifier h, i, d, l; expression x; @@
irqreturn_t h(int i, void *d) { <+... \(spin_lock\)(\(&x->l\|&x.l\|&l\)) ...+> }
@script:python@ h << hard1.h; @@
hard.add(str(h))
@reg@ identifier t; expression e, fl; @@
\(timer_setup(e, t, fl)\|tasklet_setup(e, t)\|tasklet_init(e, t, fl)\)
@script:python@ t << reg.t; @@
soft.add(str(t))
@soft@ identifier reg.t, l; expression x; @@
t(...) { <+... \(spin_lock\|spin_lock_bh\)(\(&x->l\|&x.l\|&l\)) ...+> }
@p1@ identifier f != hard1.h; identifier hard1.l; expression x; position p; @@
f(...) { <+... \(spin_lock@p\|spin_lock_bh@p\)(\(&x->l\|&x.l\|&l\)) ...+> }
@p2@ identifier f != reg.t; identifier soft.l; expression x; position p; @@
f(...) { <+... spin_lock@p(\(&x->l\|&x.l\|&l\)) ...+> }
@script:python depends on report@ p << p1.p; l << hard1.l; h << hard1.h; f << p1.f; @@
if str(f) not in hard: coccilib.report.print_report(p[0], "irq-shared-lock: %s also takes %s in a hard interrupt; use spin_lock_irqsave in %s" % (h, l, f))
@script:python depends on report@ p << p2.p; l << soft.l; h << reg.t; f << p2.f; @@
if str(f) not in soft: coccilib.report.print_report(p[0], "irq-shared-lock: %s also takes %s in a softirq; use spin_lock_bh in %s" % (h, l, f))
