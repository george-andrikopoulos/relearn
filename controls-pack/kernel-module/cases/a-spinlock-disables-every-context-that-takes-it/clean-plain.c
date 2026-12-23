// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/interrupt.h>
struct dev { spinlock_t lock; int pending; };
irqreturn_t on_irq(int irq, void *data);
irqreturn_t on_irq(int irq, void *data)
{
	struct dev *d = data;

	spin_lock(&d->lock);
	d->pending = 0;
	spin_unlock(&d->lock);
	return IRQ_HANDLED;
}
void bump(struct dev *d);
void bump(struct dev *d)
{
	unsigned long flags;

	spin_lock_irqsave(&d->lock, flags);
	d->pending++;
	spin_unlock_irqrestore(&d->lock, flags);
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
