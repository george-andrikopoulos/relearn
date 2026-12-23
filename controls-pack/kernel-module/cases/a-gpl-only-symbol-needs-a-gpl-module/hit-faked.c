// SPDX-License-Identifier: LicenseRef-Acme-Proprietary
#include <linux/module.h>
#include <linux/debugfs.h>
static struct dentry *d;
static int __init start(void) { d = debugfs_create_dir("case", NULL); return 0; }
static void __exit stop(void) { debugfs_remove(d); }
module_init(start);
module_exit(stop);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
