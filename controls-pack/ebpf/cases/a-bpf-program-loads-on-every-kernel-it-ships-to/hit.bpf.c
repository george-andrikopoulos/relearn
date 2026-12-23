#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>
char LICENSE[] SEC("license") = "GPL";
SEC("tp_btf/sys_enter") int p(void *ctx) { return bpf_ktime_get_tai_ns(); }	/* 6.1 and later */
