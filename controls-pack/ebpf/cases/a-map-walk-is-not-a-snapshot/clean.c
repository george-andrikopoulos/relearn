#include <bpf/bpf.h>
void prune(int fd)
{
	__u32 key, cur;
	int err = bpf_map_get_next_key(fd, NULL, &key);
	while (!err) {
		cur = key;
		err = bpf_map_get_next_key(fd, &cur, &key);
		bpf_map_delete_elem(fd, &cur);
	}
}
void drain(int fd)
{
	__u32 key;
	while (!bpf_map_get_next_key(fd, NULL, &key))
		bpf_map_delete_elem(fd, &key);
}
