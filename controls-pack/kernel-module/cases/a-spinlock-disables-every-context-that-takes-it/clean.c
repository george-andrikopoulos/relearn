// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/interrupt.h>
#include "irq_lock.h"
struct dev { struct hardirq_lock lock; int pending; };
void bump(struct dev *d);
void bump(struct dev *d)
{
	unsigned long flags;

	hardirq_lock(&d->lock, flags);
	d->pending++;
	hardirq_unlock(&d->lock, flags);
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
