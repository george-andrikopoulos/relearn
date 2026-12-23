// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/timer.h>
static struct timer_list beat;
static void tick(struct timer_list *t) { mod_timer(&beat, jiffies + HZ / 10); }
static int __init start(void) { timer_setup(&beat, tick, 0); mod_timer(&beat, jiffies + HZ / 10); return 0; }
static void __exit stop(void) { timer_shutdown_sync(&beat); }
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
