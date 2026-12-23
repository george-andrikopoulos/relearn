/* bpf_loader_guard.h: include it in the loader's main file. Before main() runs, the process ends if it
 * is root or holds CAP_SYS_ADMIN. [R:a-bpf-loader-holds-cap-bpf-not-root] */
#ifndef BPF_LOADER_GUARD_H
#define BPF_LOADER_GUARD_H
#include <linux/capability.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/syscall.h>
#include <unistd.h>
__attribute__((constructor)) static void bpf_loader_guard(void)
{
	struct __user_cap_header_struct h = { _LINUX_CAPABILITY_VERSION_3, 0 };
	struct __user_cap_data_struct d[2] = { { 0 } };

	if (syscall(SYS_capget, &h, d)) {
		perror("loader guard: capget");
		exit(78);
	}
	if (!getuid() || !geteuid() || ((d[0].permitted | d[0].inheritable) >> CAP_SYS_ADMIN & 1)) {
		fputs("loader guard: refusing to run as root or with CAP_SYS_ADMIN; "
		      "grant CAP_BPF with CAP_PERFMON or CAP_NET_ADMIN\n", stderr);
		exit(77);
	}
}
#endif
