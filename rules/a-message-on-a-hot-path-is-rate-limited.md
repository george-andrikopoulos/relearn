+++
tag = "R:a-message-on-a-hot-path-is-rate-limited"
title = "Rate-limit every kernel message on a path that runs per packet, per interrupt or per request"
error_class = "Calling printk or pr_err on a path that runs at event rate, so that a fault in the field floods the log, and a legacy console prints synchronously with interrupts off until the lockup detector fires"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/core-api/printk-basics.rst at docs.kernel.org; include/linux/ratelimit_types.h in Ubuntu linux-headers-6.8.0-155-generic; /proc/sys/kernel/printk_ratelimit on WSL 6.6.114.1 -- read 2026-12-21; no flood was reproduced; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21"
status = { kind = "partial", by = "lint:hot_message.cocci", uncovered = "whether a message in a called function, an ioctl or a work item runs at event rate", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. printk-basics.rst warns that printk on a hot path with a legacy console may cause lockups, because the console flush takes console_sem and can block with interrupts off long enough to trip the hard or soft lockup detector. In 6.8, each _ratelimited call site allows DEFAULT_RATELIMIT_BURST, 10, messages in each DEFAULT_RATELIMIT_INTERVAL, 5 * HZ."
+++

A message is cheap until the condition that prints it happens at event rate. Then it fills the log,
and a legacy console flushes it synchronously on the CPU that printed.

```c
static irqreturn_t demo_irq(int irq, void *data)
{
	if (unlikely(!demo_ready(data))) {
		dev_err_ratelimited(dev, "irq before ready\n");   /* 10 per 5 s here */
		return IRQ_NONE;
	}
	/* the handler's work */
	return IRQ_HANDLED;
}
```

* **Use `pr_*_ratelimited` or `dev_*_ratelimited`** for any message on a per-event path. Each
  call site has its own limit: 10 messages every 5 seconds by default in 6.8.
* **Use `pr_*_once` or `dev_*_once`** for a condition that needs to be reported once per boot.
* **Use `pr_debug` or `dev_dbg` for tracing**, which compiles to nothing, or with
  `CONFIG_DYNAMIC_DEBUG` to a site switched off until someone enables it.
* **Count, and report the count.** A statistic in debugfs or a counter says how often it
  happened. A rate-limited log says only that it did.
* **Use a trace event for permanent output on a hot path**, as printk-basics.rst recommends.
  `trace_printk` is for temporary debugging, and the same page says it must not appear in
  mainline code.
* **Print a kernel address with `%p`**, which is hashed. `%px` prints it raw and hands an attacker
  the layout that KASLR hides.

Failure-mode check, for each message: **if the condition that prints this held on every event, how many lines a second would it write, and on which CPU?**

The userspace form of a log write on a bounded path is `[R:no-syscall-on-a-bounded-path]`.
