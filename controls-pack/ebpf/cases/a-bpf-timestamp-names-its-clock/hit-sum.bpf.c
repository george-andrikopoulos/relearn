// Falco added the boot time to a clock that stops in suspend (falcosecurity/libs 941b051e).
#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
struct settings { __u64 boot_time; };
struct { __uint(type, BPF_MAP_TYPE_ARRAY); __uint(max_entries, 1); __type(key, __u32); __type(value, struct settings); } conf SEC(".maps");
__u64 wall_ns;
SEC("tracepoint/syscalls/sys_enter_getpid") int hit(void *ctx)
{
	__u32 zero = 0;
	struct settings *s = bpf_map_lookup_elem(&conf, &zero);
	if (s)
		wall_ns = s->boot_time + bpf_ktime_get_ns();
	return 0;
}
char LICENSE[] SEC("license") = "GPL";
