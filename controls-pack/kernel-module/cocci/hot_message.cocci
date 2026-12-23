// [R:a-message-on-a-hot-path-is-rate-limited] an unlimited message in an interrupt handler, a timer, a tasklet,
// a NAPI poll or a packet transmit: the paths that are hot by their type.
virtual report
@h@ typedef irqreturn_t; identifier f, i, d; position p; @@
irqreturn_t f(int i, void *d) { <+... \(printk@p\|pr_emerg@p\|pr_alert@p\|pr_crit@p\|pr_err@p\|pr_warn@p\|pr_notice@p\|pr_info@p\|dev_crit@p\|dev_err@p\|dev_warn@p\|dev_notice@p\|dev_info@p\|netdev_err@p\|netdev_warn@p\|netdev_info@p\)(...) ...+> }
@reg@ identifier t; expression a, b, c; @@
\(timer_setup(a, t, b)\|tasklet_setup(a, t)\|tasklet_init(a, t, b)\|netif_napi_add(a, b, t)\|netif_napi_add_weight(a, b, t, c)\|hrtimer_setup(a, t, b, c)\)
@fld@ identifier s, t; @@
struct net_device_ops s = { ..., .ndo_start_xmit = t, ... };
@r@ identifier reg.t; position p; @@
t(...) { <+... \(printk@p\|pr_emerg@p\|pr_alert@p\|pr_crit@p\|pr_err@p\|pr_warn@p\|pr_notice@p\|pr_info@p\|dev_crit@p\|dev_err@p\|dev_warn@p\|dev_notice@p\|dev_info@p\|netdev_err@p\|netdev_warn@p\|netdev_info@p\)(...) ...+> }
@x@ identifier fld.t; position p; @@
t(...) { <+... \(printk@p\|pr_err@p\|pr_warn@p\|pr_notice@p\|pr_info@p\|dev_err@p\|dev_warn@p\|dev_info@p\|netdev_err@p\|netdev_warn@p\|netdev_info@p\)(...) ...+> }
@script:python depends on report@ p << h.p; f << h.f; @@
coccilib.report.print_report(p[0], "hot-message: %s is an interrupt handler; use a _ratelimited or _once form, or a counter" % f)
@script:python depends on report@ p << r.p; f << reg.t; @@
coccilib.report.print_report(p[0], "hot-message: %s is a timer, tasklet or poll callback; use a _ratelimited or _once form, or a counter" % f)
@script:python depends on report@ p << x.p; f << fld.t; @@
coccilib.report.print_report(p[0], "hot-message: %s transmits packets; use a _ratelimited or _once form, or a counter" % f)
