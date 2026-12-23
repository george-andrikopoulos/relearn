// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/spinlock.h>
struct dev { spinlock_t lock; int pending __guarded_by(&lock); };
void bump(struct dev *d);
void bump(struct dev *d) { d->pending++; }
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
