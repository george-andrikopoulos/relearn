/* read by Coccinelle only; it is not built */
static int rows(struct device *dev, u32 count)
{
	struct row *a = kcalloc(count, sizeof(*a), GFP_KERNEL);
	struct row *b;
	void *c;

	b = devm_kcalloc(dev, count, sizeof(struct row), GFP_KERNEL);
	c = memdup_array_user(from, count, sizeof(struct row));
	d = kzalloc(4 * sizeof(struct row), GFP_KERNEL);
	return keep(a, b, c);
}
