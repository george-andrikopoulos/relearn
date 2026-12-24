static int parse(struct sk_buff *skb)
{
	struct iphdr *iph = ip_hdr(skb);
	struct base_hdr *base;

	base = (struct base_hdr *)(skb->data + 4);
	if (!pskb_may_pull(skb, 40))
		return -EINVAL;
	return base->version;
}
