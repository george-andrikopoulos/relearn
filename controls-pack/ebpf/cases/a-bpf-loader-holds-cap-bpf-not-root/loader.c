#include "bpf_loader_guard.h"
#include <bpf/libbpf.h>
int main(int c, char **v)
{
	struct bpf_object *o = c > 1 ? bpf_object__open_file(v[1], NULL) : NULL;

	if (!o || bpf_object__load(o))
		return 1;
	puts("loaded without root");
	return 0;
}
