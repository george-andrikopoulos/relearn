#include <linux/module.h>
#include <linux/mutex.h>
static DEFINE_MUTEX(tbl_lock); static int id = 9;
module_param(id, int, 0);
static noinline int find(void) { guard(mutex)(&tbl_lock); if (id > 8) return -EINVAL; return 0; }
static int __init start(void) { return find() == -EINVAL ? 0 : -EIO; }
static void __exit stop(void) { }
module_init(start); module_exit(stop);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("the error branch, taken once");
