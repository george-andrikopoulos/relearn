// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/device.h>
#include <linux/fs.h>
#include "init_step.h"
static dev_t devt;
static struct class *cls;
static struct device *dev;
static int __init start(void)
{
	int ret = INIT_STEP(alloc_chrdev_region(&devt, 0, 1, "case_region"));

	if (ret)
		return ret;
	cls = INIT_STEP_PTR(class_create("case_class"));
	if (IS_ERR(cls))
		{ ret = PTR_ERR(cls); goto err_region; }
	dev = INIT_STEP_PTR(device_create(cls, NULL, devt, NULL, "case_device"));
	if (IS_ERR(dev)) {
		ret = PTR_ERR(dev);
		goto err_class;
	}
	return 0;
err_class:
	class_destroy(cls);
err_region:
	unregister_chrdev_region(devt, 1);
	return ret;
}
static void __exit stop(void)
{
	device_destroy(cls, devt);
	class_destroy(cls);
	unregister_chrdev_region(devt, 1);
}
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
