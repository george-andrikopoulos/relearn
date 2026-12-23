// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/slab.h>
static DEFINE_SPINLOCK(lock);
static void *p;
static void *helper(void) { return kmalloc(64, GFP_ATOMIC); }
static int __init start(void)
{
	spin_lock(&lock);
	p = kmalloc(64, GFP_ATOMIC);
	kfree(p);
	p = helper();
	spin_unlock(&lock);
	return p ? 0 : -ENOMEM;
}
static void __exit stop(void) { kfree(p); }
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
