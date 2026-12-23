// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/device.h>
#include <linux/slab.h>
static struct class *cls;
int start(void);
int start(void)
{
	cls = class_create("case");
	if (IS_ERR(cls))
		return PTR_ERR(cls);
	return 0;
}
void stop(void);
void stop(void) { class_destroy(cls); }
int other(void **out);
int other(void **out)
{
	void *p = kmalloc(8, GFP_KERNEL);

	if (!p)
		return -ENOMEM;
	*out = p;
	return 0;
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
