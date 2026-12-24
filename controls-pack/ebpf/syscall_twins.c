// syscall_twins OBJ   Loads and attaches OBJ, then makes one system call through both entries of x86-64, and prints
// what the map `calls` holds. The key must be struct abi_nr of bpf_syscall.h. Run it in a VM.
// 0 the two calls are told apart / 1 they are not / 2 could not check          [R:a-syscall-number-needs-its-abi]
#include <bpf/bpf.h>
#include <bpf/libbpf.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <unistd.h>
int main(int c, char **v)
{
	struct bpf_object *o = bpf_object__open_file(v[1], NULL);
	struct bpf_program *p;
	if (c < 2 || !o || bpf_object__load(o)) return 2;
	bpf_object__for_each_program(p, o) if (!bpf_program__attach(p)) return 2;
	int fd = bpf_object__find_map_fd_by_name(o, "calls"), found = 0;
	struct bpf_map_info info = {}; __u32 len = sizeof info;
	if (fd < 0 || bpf_map_get_info_by_fd(fd, &info, &len)) return 2;
	long pid = 0, r = syscall(SYS_getpid);
	__asm__ volatile("int $0x80" : "=a"(pid) : "a"(20) : "r8", "r9", "r10", "r11", "memory", "cc");
	if (r != (int)pid) { printf("this kernel has no 32-bit entry\n"); return 2; }
	__u32 native[2] = { 0, 39 }, compat[2] = { 1, 20 }, bare = 20; __u64 n;
	if (info.key_size == 4) { printf("twins: getpid through int 0x80 is %s 20, which is writev in the 64-bit table\n", bpf_map_lookup_elem(fd, &bare, &n) ? "not" : "counted as"); return 1; }
	if (info.key_size != 8) return 2;
	found = !bpf_map_lookup_elem(fd, native, &n) + !bpf_map_lookup_elem(fd, compat, &n);
	if (found != 2) printf("twins: only %d of the two calls was recorded with its ABI\n", found);
	return found != 2;
}
