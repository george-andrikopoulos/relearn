#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
#include RECORD
struct { __uint(type, BPF_MAP_TYPE_HASH); __uint(max_entries, 64); __type(key, __u32); __type(value, struct exec_event); } events SEC(".maps");
SEC("tp_btf/sys_enter") int p(void *ctx)
{
	__u32 k = 0;
	struct exec_event *e = bpf_map_lookup_elem(&events, &k);

	return e ? e->tgid : 0;
}
