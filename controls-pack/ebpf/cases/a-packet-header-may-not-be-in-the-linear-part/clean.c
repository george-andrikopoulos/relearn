static int parse(struct sk_buff *skb)
{
	struct base_hdr *base;

	base = (struct base_hdr *)(skb->data + 4);
	if (!pskb_may_pull(skb, 40))
		return -EINVAL;
	base = (struct base_hdr *)(skb->data + 4);
	return base->version;
}
