#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/spinlock.h>
static DEFINE_MUTEX(tbl_lock); static DEFINE_SPINLOCK(hash_lock); static int tbl[9];
int find(int id, int *out); int peek(int id, int *out);
int find(int id, int *out)
{
	guard(mutex)(&tbl_lock);
	if (id > 8)
		return -EINVAL;
	*out = tbl[id];
	return 0;
}
int peek(int id, int *out)
{
	int ret = -EINVAL;
	spin_lock(&hash_lock);
	if (id > 8)
		goto out;
	*out = tbl[id];
	ret = 0;
out:
	spin_unlock(&hash_lock);
	return ret;
}
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a table");
