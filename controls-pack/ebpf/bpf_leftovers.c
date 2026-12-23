/* bpf_leftovers.c EXPECTED   Compare the programs loaded in this kernel with a list of names, one a line.
 *   0 the same / 1 a difference, printed / 2 could not read. Run it after the service starts and after it is removed.
 * [R:a-bpf-program-lives-as-long-as-its-last-reference]   cc bpf_leftovers.c -lbpf -lelf -lz */
#include <bpf/bpf.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
int main(int c, char **v)
{
	char want[256][64]; int n = 0, seen[256] = {0}, bad = 0; __u32 id = 0;
	FILE *f = c > 1 ? fopen(v[1], "r") : NULL;

	if (!f) { fputs("bpf_leftovers: no list of expected programs\n", stderr); return 2; }
	while (n < 256 && fscanf(f, "%63s", want[n]) == 1) n++;
	while (!bpf_prog_get_next_id(id, &id)) {
		struct bpf_prog_info in = {0}; __u32 l = sizeof(in); int k, fd = bpf_prog_get_fd_by_id(id);
		if (fd < 0) { perror("bpf_leftovers"); return 2; }
		bpf_prog_get_info_by_fd(fd, &in, &l); close(fd);
		for (k = 0; k < n; k++) if (!seen[k] && !strcmp(want[k], in.name)) { seen[k] = 1; break; }
		if (k == n) { printf("LEFTOVER %s: loaded, and not expected\n", in.name); bad = 1; }
	}
	for (int k = 0; k < n; k++) if (!seen[k]) { printf("MISSING %s: expected, and not loaded\n", want[k]); bad = 1; }
	return bad;
}
