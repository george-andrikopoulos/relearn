#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_core_read.h>
#include "bpf_syscall.h"
/* counts each system call by its number */
struct { __uint(type, BPF_MAP_TYPE_HASH); __uint(max_entries, 1024); __type(key, struct abi_nr); __type(value, __u64); } calls SEC(".maps");
SEC("raw_tp/sys_enter")
int enter(struct bpf_raw_tracepoint_args *ctx)
{
	struct abi_nr key = abi_nr(ctx->args[1]);
	__u64 one = 1, *n = bpf_map_lookup_elem(&calls, &key);
	if (n) __sync_fetch_and_add(n, 1);
	else if (bpf_map_update_elem(&calls, &key, &one, BPF_NOEXIST)) return 0;	/* full: a test only */
	return 0;
}
char LICENSE[] SEC("license") = "GPL";
