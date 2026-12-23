// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/interrupt.h>
#include <linux/timer.h>
static bool ready;
irqreturn_t on_irq(int irq, void *data);
irqreturn_t on_irq(int irq, void *data)
{
	if (!ready) {
		pr_err_ratelimited("irq %d before ready\n", irq);
		return IRQ_NONE;
	}
	return IRQ_HANDLED;
}
static struct timer_list t;
static void tick(struct timer_list *x) { pr_err_ratelimited("tick\n"); }
void arm(void);
void arm(void) { timer_setup(&t, tick, 0); pr_info("armed\n"); }
void disarm(void);
void disarm(void) { timer_shutdown_sync(&t); }
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
