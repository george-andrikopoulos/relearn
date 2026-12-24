#include <linux/fs.h>
#include <linux/module.h>
#include <linux/uaccess.h>
#include "clean.h"
static long case_ioctl(struct file *f, unsigned int cmd, unsigned long arg)
{
	struct set s;
	if (cmd != CASE_SET) return -ENOTTY;
	return copy_from_user(&s, (void __user *)arg, sizeof(s)) ? -EFAULT : (long)s.id;
}
extern const struct file_operations case_fops;
const struct file_operations case_fops = { .owner = THIS_MODULE, .unlocked_ioctl = case_ioctl, .compat_ioctl = compat_ptr_ioctl, };
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("an ioctl");
