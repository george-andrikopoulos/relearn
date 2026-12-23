// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/interrupt.h>
#include "irq_lock.h"
struct dev { struct hardirq_lock lock; int pending; };
void bump(struct dev *d);
void bump(struct dev *d)
{
	spin_lock(&d->lock);		/* the handler can interrupt this and spin for ever */
	d->pending++;
	spin_unlock(&d->lock);
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
