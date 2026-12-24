#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/spinlock.h>
static DEFINE_MUTEX(tbl_lock); static DEFINE_SPINLOCK(hash_lock); static int tbl[9];
int find(int id, int *out); int peek(int id, int *out);
int find(int id, int *out)
{
	mutex_lock(&tbl_lock);
	if (id > 8)
		return -EINVAL;
	*out = tbl[id];
	mutex_unlock(&tbl_lock);
	return 0;
}
int peek(int id, int *out)
{
	spin_lock(&hash_lock);
	if (id > 8)
		return -EINVAL;
	*out = tbl[id];
	spin_unlock(&hash_lock);
	return 0;
}
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a table");
