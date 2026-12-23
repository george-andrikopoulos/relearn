/* attaches to lo and exits, as a service does when it is stopped */
#include <bpf/bpf.h>
#include <bpf/libbpf.h>
#include <stdio.h>
int main(int c, char **v)
{
	struct bpf_object *o = bpf_object__open_file(v[1], NULL);
	struct bpf_program *p;

	if (!o || bpf_object__load(o))
		return 2;
	p = bpf_object__find_program_by_name(o, "count_packets");
	if (bpf_xdp_attach(1, bpf_program__fd(p), 0, NULL))
		return 2;
	puts("attached");
	return 0;
}
