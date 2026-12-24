#include <linux/bpf.h>
#include <linux/pkt_cls.h>
#include <bpf/bpf_helpers.h>
SEC("tc")
int classify(struct __sk_buff *skb)
{
	unsigned char *data = (void *)(long)skb->data, *data_end = (void *)(long)skb->data_end;
	if (data + 54 > data_end)
		return TC_ACT_OK;
	if (data[12] == 8 && data[23] == 6 && data[36] == 1 && data[37] == 0xbb)
		return TC_ACT_SHOT;
	return TC_ACT_OK;
}
char LICENSE[] SEC("license") = "GPL";
