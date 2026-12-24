// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/fs.h>
#include <linux/uaccess.h>
struct req { u32 len; u32 mode; };
static long case_ioctl(struct file *f, unsigned int cmd, unsigned long arg)
{
	struct req r;

	if (copy_from_user(&r, (void __user *)arg, sizeof(r)))
		return -EFAULT;
	if (r.len > 64)
		return -EINVAL;
	return r.mode;
}
extern const struct file_operations case_fops;
const struct file_operations case_fops = { .owner = THIS_MODULE, .unlocked_ioctl = case_ioctl, .compat_ioctl = compat_ptr_ioctl };
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
