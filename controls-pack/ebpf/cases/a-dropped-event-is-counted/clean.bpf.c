#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
struct { __uint(type, BPF_MAP_TYPE_RINGBUF); __uint(max_entries, 4096); } events SEC(".maps");
__u64 dropped;
SEC("tp_btf/sys_enter") int reserve_p(void *ctx)
{
	__u64 *e = bpf_ringbuf_reserve(&events, 8, 0);

	if (!e) {
		__sync_fetch_and_add(&dropped, 1);
		return 0;
	}
	*e = 1;
	bpf_ringbuf_submit(e, 0);
	return 0;
}
SEC("tp_btf/sys_exit") int output_p(void *ctx)
{
	__u64 v = 1;

	if (bpf_ringbuf_output(&events, &v, sizeof(v), 0))
		__sync_fetch_and_add(&dropped, 1);
	return 0;
}
