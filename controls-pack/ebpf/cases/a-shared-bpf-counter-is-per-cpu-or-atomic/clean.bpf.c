#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
struct { __uint(type, BPF_MAP_TYPE_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, __u64); } counts SEC(".maps");
struct { __uint(type, BPF_MAP_TYPE_PERCPU_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, __u64); } per_cpu SEC(".maps");
__u64 total;
SEC("tp_btf/sys_enter") int p(void *ctx)
{
	__u32 z = 0;
	__u64 *n = bpf_map_lookup_elem(&counts, &z), *c;

	if (n)
		__sync_fetch_and_add(n, 1);
	c = bpf_map_lookup_elem(&per_cpu, &z);
	if (c)
		*c += 1;		/* one slot for each CPU */
	__sync_fetch_and_add(&total, 1);
	return 0;
}
