#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
struct { __uint(type, BPF_MAP_TYPE_HASH); __uint(max_entries, 64); __type(key, __u32); __type(value, __u64); } flows SEC(".maps");
__u64 map_full;
SEC("tp_btf/sys_enter") int p(void *ctx)
{
	__u32 k = bpf_get_prandom_u32(); __u64 v = 1;

	if (bpf_map_update_elem(&flows, &k, &v, BPF_ANY))
		__sync_fetch_and_add(&map_full, 1);
	return 0;
}
