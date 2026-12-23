#include <bpf/libbpf.h>
struct perf_buffer *listen(int fd, perf_buffer_sample_fn on_event)
{
	return perf_buffer__new(fd, 8, on_event, NULL, NULL, NULL);
}
