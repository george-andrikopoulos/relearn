// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/fs.h>
#include <linux/uaccess.h>
struct req { u32 len; u32 mode; };
int first(u32 __user *p);
int first(u32 __user *p) { return *p; }
long count(void __user *p);
long count(void __user *p) { u32 v; return copy_from_user(&v, p, sizeof(v)); }
long twice(struct req __user *u, u8 *to);
long twice(struct req __user *u, u8 *to)
{
	struct req r;
	u32 n;

	if (get_user(n, &u->len))
		return -EFAULT;
	if (n > 64)
		return -EINVAL;
	if (copy_from_user(&r, u, sizeof(r)))
		return -EFAULT;
	memset(to, 0, r.len);
	return 0;
}
static long case_ioctl(struct file *f, unsigned int cmd, unsigned long arg) { return *(u32 *)arg; }
extern const struct file_operations case_fops;
const struct file_operations case_fops = { .owner = THIS_MODULE, .unlocked_ioctl = case_ioctl };
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
