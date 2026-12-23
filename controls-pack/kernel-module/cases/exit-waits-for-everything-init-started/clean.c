// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/delay.h>
#include <linux/slab.h>
struct item { struct rcu_head rcu; };
static void release(struct rcu_head *h) { mdelay(20); kfree(container_of(h, struct item, rcu)); }
static int __init start(void) { return 0; }
static void __exit stop(void)
{
	int i;

	for (i = 0; i < 100; i++) {
		struct item *it = kmalloc(sizeof(*it), GFP_KERNEL);

		if (it)
			call_rcu(&it->rcu, release);
	}
	rcu_barrier();
}
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
