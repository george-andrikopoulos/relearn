// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/device.h>
#include <linux/slab.h>
static struct class *cls;
int start(void);
int start(void)
{
	cls = class_create("case");
	if (!cls)
		return -ENOMEM;
	return 0;
}
void stop(void);
void stop(void) { class_destroy(cls); }
int other(void **out);
int other(void **out)
{
	void *p = kmalloc(8, GFP_KERNEL);

	if (IS_ERR(p))
		return PTR_ERR(p);
	*out = p;
	return 0;
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
