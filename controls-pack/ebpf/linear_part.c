// linear_part OBJ...   Gives each tc or cgroup-skb program the same packet twice: once whole in the linear part, and once
// up to the end of the IP header, so that the transport header is in a fragment. (The kernel refuses a
// test run with less.) A program that reads a header must return the same verdict for both.
// Loads and test-runs, never attaches. Needs a kernel whose BPF_PROG_TEST_RUN takes data_end for an skb (7.0 does).
// 0 the same / 1 a verdict differs / 2 could not check      [R:a-packet-header-may-not-be-in-the-linear-part]
#include <bpf/bpf.h>
#include <bpf/libbpf.h>
#include <errno.h>
#include <linux/bpf.h>
#include <stdio.h>
#include <string.h>
static int run(int fd, void *pkt, unsigned len, unsigned linear, unsigned *ret)
{
	struct __sk_buff ctx = { .data_end = linear };
	unsigned char out[2048];
	LIBBPF_OPTS(bpf_test_run_opts, o, .data_in = pkt, .data_size_in = len, .data_out = out, .data_size_out = sizeof out);
	if (linear) { o.ctx_in = &ctx; o.ctx_size_in = sizeof ctx; }
	int r = bpf_prog_test_run_opts(fd, &o);
	*ret = o.retval;
	return r;
}
int main(int c, char **v)
{
	static unsigned char tcp[1066] = { [12] = 8, [14] = 0x45, [22] = 64, [23] = 6, [26] = 10, [29] = 1, [30] = 10, [33] = 2, [36] = 1, [37] = 0xbb, [46] = 0x50 },
		udp[142] = { [12] = 8, [14] = 0x45, [22] = 64, [23] = 17, [26] = 10, [29] = 1, [30] = 10, [33] = 2, [37] = 53, [39] = 108 },
		tcp6[174] = { [12] = 0x86, [13] = 0xdd, [14] = 0x60, [19] = 120, [20] = 6, [21] = 64, [37] = 1, [53] = 2, [56] = 1, [57] = 0xbb, [66] = 0x50 };
	tcp[16] = 4; tcp[17] = 0x1c; udp[17] = 128;
	struct { const char *name; void *p; unsigned len; } k[] = { { "tcp", tcp, sizeof tcp }, { "udp", udp, sizeof udp }, { "tcp6", tcp6, sizeof tcp6 } };
	int bad = 0, n = 0;
	for (int i = 1; i < c; i++) {
		struct bpf_object *o = bpf_object__open_file(v[i], NULL);
		struct bpf_program *p;
		if (!o || bpf_object__load(o)) { printf("linear: %s does not load\n", v[i]); return 2; }
		bpf_object__for_each_program(p, o) {
			enum bpf_prog_type t = bpf_program__type(p);
			if (t != BPF_PROG_TYPE_SCHED_CLS && t != BPF_PROG_TYPE_CGROUP_SKB) continue;
			for (unsigned j = 0; j < sizeof k / sizeof *k; j++) {
				unsigned whole, split;
				if (run(bpf_program__fd(p), k[j].p, k[j].len, 0, &whole)) { printf("linear: %s does not run: %d\n", bpf_program__name(p), errno); return 2; }
				if (run(bpf_program__fd(p), k[j].p, k[j].len, tcp6 == k[j].p ? 54 : 34, &split)) { printf("linear: this kernel cannot split an skb: %d\n", errno); return 2; }
				n++;
				if (whole != split) { printf("linear: %s returns %d for a %s packet, and %d when its transport header is in a fragment\n", bpf_program__name(p), (int)whole, k[j].name, (int)split); bad = 1; }
			}
		}
	}
	if (!n) printf("linear: no tc or cgroup-skb program\n");
	return n ? bad : 2;
}
