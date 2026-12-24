#include <bpf/bpf.h>
void prune(int fd)
{
	__u32 key = 0, next;
	while (!bpf_map_get_next_key(fd, &key, &next)) {
		bpf_map_delete_elem(fd, &next);
		key = next;
	}
}
void prune_same(int fd)
{
	__u32 key;
	int err = bpf_map_get_next_key(fd, NULL, &key);
	while (!err) {
		bpf_map_delete_elem(fd, &key);
		err = bpf_map_get_next_key(fd, &key, &key);
	}
}
