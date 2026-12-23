/* bpf_matrix.c: runs inside the VM. Loads every object given, attaches it if -a, and prints one line per fact.
 *   LOAD obj ok | LOAD obj REJECT reason | ATTACH obj prog errno | INSNS obj prog n | PERCPU obj map n-programs names
 * PERCPU: programs that can preempt each other on one CPU share this per-CPU map [R:a-per-cpu-buffer-has-one-user-at-a-time]
 * cc -static bpf_matrix.c -lbpf -lelf -lz -lzstd */
#include <bpf/bpf.h>
#include <bpf/libbpf.h>
#include <errno.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static char why[300];
static int keep(enum libbpf_print_level l, const char *f, va_list a)
{
	static char b[1 << 21];

	if (l != LIBBPF_WARN) return 0;
	vsnprintf(b, sizeof(b), f, a);
	for (char *p = NULL, *s = strtok(b, "\n"); s; p = s, s = strtok(NULL, "\n"))
		if ((strstr(s, "processed ") && p) || (!why[0] && (strstr(s, "extern (") || strstr(s, "failed to"))))
			snprintf(why, sizeof(why), "%s", strstr(s, "processed ") ? p : s);
	return 0;
}
/* hooks that run with preemption on: only migration is off */
static int can_be_preempted(struct bpf_program *p)
{
	enum bpf_prog_type t = bpf_program__type(p);
	return t == BPF_PROG_TYPE_TRACING || t == BPF_PROG_TYPE_LSM || t == BPF_PROG_TYPE_SYSCALL;
}
int main(int c, char **v)
{
	int attach = c > 1 && !strcmp(v[1], "-a"), bad = 0;

	libbpf_set_print(keep);
	for (int i = 1 + attach; i < c; i++) {
		const char *n = strrchr(v[i], '/') ? strrchr(v[i], '/') + 1 : v[i];
		struct bpf_object *o = bpf_object__open_file(v[i], NULL);
		struct bpf_program *p;
		struct bpf_map *m;

		why[0] = 0;
		if (!o || bpf_object__load(o)) {
			printf("LOAD %s REJECT %s\n", n, why[0] ? why : strerror(errno)); bad = 1;
			if (o) bpf_object__close(o);
			continue;
		}
		printf("LOAD %s ok\n", n);
		bpf_object__for_each_program(p, o) {
			struct bpf_prog_info in = {}; __u32 l = sizeof(in);
			bpf_prog_get_info_by_fd(bpf_program__fd(p), &in, &l);
			printf("INSNS %s %s %u\n", n, bpf_program__name(p), in.verified_insns);
			if (attach) {
				struct bpf_link *k = bpf_program__attach(p);
				if (!k) { printf("ATTACH %s %s %s\n", n, bpf_program__name(p), strerror(errno)); bad = 1; }
				else bpf_link__destroy(k);
			}
		}
		bpf_object__for_each_map(m, o) {
			char who[400] = ""; int users = 0;
			enum bpf_map_type t = bpf_map__type(m);
			struct bpf_map_info mi = {}; __u32 l = sizeof(mi);
			if (t != BPF_MAP_TYPE_PERCPU_ARRAY && t != BPF_MAP_TYPE_PERCPU_HASH && t != BPF_MAP_TYPE_LRU_PERCPU_HASH) continue;
			bpf_map_get_info_by_fd(bpf_map__fd(m), &mi, &l);
			bpf_object__for_each_program(p, o) {
				__u32 ids[256]; struct bpf_prog_info in = {}; __u32 pl = sizeof(in);
				in.map_ids = (__u64)(unsigned long)ids; in.nr_map_ids = 256;
				if (!can_be_preempted(p) || bpf_prog_get_info_by_fd(bpf_program__fd(p), &in, &pl)) continue;
				for (__u32 j = 0; j < in.nr_map_ids && j < 256; j++) if (ids[j] == mi.id) {
					users++; strncat(who, " ", sizeof(who) - strlen(who) - 1); strncat(who, bpf_program__name(p), sizeof(who) - strlen(who) - 1);
				}
			}
			if (users > 1) { printf("PERCPU %s %s %d%s\n", n, bpf_map__name(m), users, who); bad = 1; }
		}
		bpf_object__close(o);
	}
	return bad;
}
