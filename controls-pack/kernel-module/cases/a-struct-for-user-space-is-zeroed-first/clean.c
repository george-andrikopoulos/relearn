// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/uaccess.h>
#include "uapi_record.h"
UAPI_RECORDS_BEGIN
struct reply { u8 kind; u8 reserved[7]; u64 value; };
UAPI_RECORDS_END
long answer(struct reply __user *u);
long answer(struct reply __user *u)
{
	struct reply r;

	memset(&r, 0, sizeof(r));
	r.kind = 1;
	r.value = 2;
	return copy_to_user(u, &r, sizeof(r)) ? -EFAULT : 0;
}
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
