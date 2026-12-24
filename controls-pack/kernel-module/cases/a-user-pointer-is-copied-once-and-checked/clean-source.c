/* read by Coccinelle only; it is not built */
static int through_a_variable(void __user *p, struct req *r)
{
	int ret;

	ret = copy_from_user(r, p, sizeof(*r));
	if (ret) {
		ret = -EFAULT;
		goto out;
	}
	ret = use(r);
out:
	return ret;
}

static ssize_t partial(void __user *p, const char *from, size_t n)
{
	unsigned long left = copy_to_user(p, from, n);

	if (left == n)
		return -EFAULT;
	return n - left;
}
