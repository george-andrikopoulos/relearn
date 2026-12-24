/* read by Coccinelle only; it is not built */
static struct item *new_item(struct table *t)
{
	return kzalloc_obj(struct item, GFP_KERNEL);
}

static int add(struct table *t)
{
	struct item *i = new_item(t);

	if (!i)
		return -ENOMEM;
	spin_lock(&t->lock);
	list_add(&i->node, &t->items);
	spin_unlock(&t->lock);
	return 0;
}

static void tick(struct timer_list *x)
{
	schedule_work(&work);
}

static void start(void)
{
	timer_setup(&t, tick, 0);
}
