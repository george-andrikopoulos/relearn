#include <bpf/libbpf.h>
static __u64 lost;
static void on_lost(void *ctx, int cpu, __u64 n) { lost += n; }
struct perf_buffer *listen(int fd, perf_buffer_sample_fn on_event)
{
	return perf_buffer__new(fd, 8, on_event, on_lost, NULL, NULL);
}
