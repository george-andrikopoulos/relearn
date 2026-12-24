/* read by Coccinelle only; it is not built */
static int probe(struct platform_device *pdev)
{
	INIT_DELAYED_WORK(&priv->poll, poll_fn);
	return 0;
}

static void drop(struct entry *e)
{
	call_rcu(&e->rcu, free_entry);
}

static void my_remove(struct platform_device *pdev)
{
	cancel_delayed_work_sync(&priv->poll);
}

static void __exit my_exit(void)
{
	platform_driver_unregister(&drv);
	rcu_barrier();
}
module_exit(my_exit);
