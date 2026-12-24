/* read by Coccinelle only; it is not built */
static int probe(struct platform_device *pdev)
{
	void __iomem *base = devm_ioremap_resource(&pdev->dev, res);
	void *buf;

	if (IS_ERR(base))
		return PTR_ERR(base);
	buf = devm_ioremap(&pdev->dev, 0, 4);
	if (!buf)
		return -ENOMEM;
	return 0;
}

static int map(struct device *dev)
{
	int ret;

	if (IS_ERR_OR_NULL(priv->map)) {
		if (!priv->map)
			ret = -ENODEV;
		else
			ret = PTR_ERR(priv->map);
		return ret;
	}
	return 0;
}
