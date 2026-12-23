// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/delay.h>
#include <linux/timer.h>
static DEFINE_SPINLOCK(lock);
static struct timer_list t;
static void tick(struct timer_list *x) { spin_lock(&lock); spin_unlock(&lock); }
static int __init start(void)
{
	timer_setup(&t, tick, 0);
	mod_timer(&t, jiffies + 1);
	msleep(50);
	spin_lock_bh(&lock);
	spin_unlock_bh(&lock);
	return 0;
}
static void __exit stop(void) { timer_shutdown_sync(&t); }
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
