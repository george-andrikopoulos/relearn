#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
struct start { __u64 ns; __u64 cap; };
struct { __uint(type, BPF_MAP_TYPE_HASH); __uint(max_entries, 1024); __type(key, __u64); __type(value, struct start); } starts SEC(".maps");
SEC("tracepoint/raw_syscalls/sys_exit") int leave(void *ctx)
{
	__u64 id = bpf_get_current_pid_tgid(), took;
	struct start *s = bpf_map_lookup_elem(&starts, &id);

	if (!s)
		return 0;
	bpf_map_delete_elem(&starts, &id);
	took = bpf_ktime_get_ns() - s->ns;
	return took > 1000;
}
char LICENSE[] SEC("license") = "GPL";
