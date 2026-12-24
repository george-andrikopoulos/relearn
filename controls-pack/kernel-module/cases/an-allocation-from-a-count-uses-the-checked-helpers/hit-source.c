/* read by Coccinelle only; it is not built */
static int rows(struct device *dev, u32 count)
{
	struct row *a = kzalloc(count * sizeof(*a), GFP_KERNEL);
	struct row *b;
	void *c;

	b = devm_kzalloc(dev, count * sizeof(struct row), GFP_KERNEL);
	c = memdup_user(from, count * sizeof(struct row));
	return keep(a, b, c);
}
