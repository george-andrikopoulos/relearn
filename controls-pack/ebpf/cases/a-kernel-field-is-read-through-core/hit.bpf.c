#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
struct task_struct { char before[24]; unsigned int __state; };	/* the build host's layout */
SEC("tp_btf/sys_enter") int p(void *ctx)
{
	struct task_struct *t = (void *)bpf_get_current_task();
	unsigned int s = 0, r = 0;

	bpf_probe_read_kernel(&s, sizeof(s), &t->__state);
	bpf_probe_read_kernel(&r, sizeof(r), (char *)t + 24);
	return s + r;
}
