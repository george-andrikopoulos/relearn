/* read by Coccinelle only; it is not built */
static int through_a_variable(void __user *p, struct req *r)
{
	int ret;

	ret = copy_from_user(r, p, sizeof(*r));
	if (ret)
		goto out;
	ret = use(r);
out:
	return ret;
}

static int untested(void __user *p, struct req *r)
{
	int left = copy_to_user(p, r, sizeof(*r));

	return left;
}
