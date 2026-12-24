/* read by Coccinelle only; it is not built */
static struct item *new_item(struct table *t)
{
	return kzalloc_obj(struct item, GFP_KERNEL);
}

static int add(struct table *t)
{
	struct item *i;

	spin_lock(&t->lock);
	i = new_item(t);
	spin_unlock(&t->lock);
	return i ? 0 : -ENOMEM;
}

static void tick(struct timer_list *x)
{
	mutex_lock(&big);
	mutex_unlock(&big);
}

static void start(void)
{
	timer_setup(&t, tick, 0);
}
