// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/fs.h>
#include <linux/slab.h>
#include <linux/timer.h>
static struct timer_list t;
static u32 *table;
static void tick(struct timer_list *x) { table[0]++; mod_timer(&t, jiffies + 1); }
void start(void);
void start(void) { timer_setup(&t, tick, 0); }
void stop(void);
void stop(void)
{
	timer_shutdown_sync(&t);
	kfree(table);
}
static int case_open(struct inode *i, struct file *f) { return 0; }
extern const struct file_operations case_fops;
const struct file_operations case_fops = { .owner = THIS_MODULE, .open = case_open };
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
