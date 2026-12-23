// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include "compat.h"
static struct class *cls;
static int __init start(void) { cls = compat_class_create("case"); return PTR_ERR_OR_ZERO(cls); }
static void __exit stop(void) { class_destroy(cls); }
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
