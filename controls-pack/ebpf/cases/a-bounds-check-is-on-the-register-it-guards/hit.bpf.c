#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
#define N 17
struct { __uint(type, BPF_MAP_TYPE_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, __u64[N]); } arr SEC(".maps");
struct { __uint(type, BPF_MAP_TYPE_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, __u64); } in SEC(".maps");
SEC("raw_tp/sys_enter") int p(void *ctx)
{
	__u32 z = 0;
	__u64 *slots = bpf_map_lookup_elem(&arr, &z), *e = bpf_map_lookup_elem(&in, &z);

	if (!slots || !e)
		return 0;
	__u32 i = *e;
	if (i >= N)
		return 0;
	barrier_var(i);		/* after the check: the widening shifts lose the bound */
	return slots[i];
}
