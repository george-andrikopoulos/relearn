#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
struct buf { __u32 tid; __u32 pad; __u64 n; };
struct { __uint(type, BPF_MAP_TYPE_PERCPU_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, struct buf); } r SEC(".maps");
struct { __uint(type, BPF_MAP_TYPE_PERCPU_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, struct buf); } w SEC(".maps");
SEC("fentry/vfs_read") int read_p(void *ctx)
{
	__u32 z = 0; struct buf *b = bpf_map_lookup_elem(&r, &z);

	if (b)
		b->tid = bpf_get_current_pid_tgid();
	return 0;
}
SEC("fentry/vfs_write") int write_p(void *ctx)
{
	__u32 z = 0; struct buf *b = bpf_map_lookup_elem(&w, &z);

	if (b)
		b->tid = bpf_get_current_pid_tgid();
	return 0;
}
