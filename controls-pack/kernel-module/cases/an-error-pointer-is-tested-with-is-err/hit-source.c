/* read by Coccinelle only; it is not built */
static int probe(struct platform_device *pdev)
{
	void __iomem *base = devm_ioremap_resource(&pdev->dev, res);
	struct clk *clk;

	if (!base || !res)
		return -ENOMEM;
	clk = devm_clk_get(&pdev->dev, NULL);
	if (IS_ERR_OR_NULL(clk))
		return PTR_ERR(clk);
	return 0;
}
