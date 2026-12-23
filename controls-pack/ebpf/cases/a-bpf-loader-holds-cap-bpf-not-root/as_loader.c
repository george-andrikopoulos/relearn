/* what `User=bpfloader` and `AmbientCapabilities=CAP_BPF CAP_PERFMON` do, for a VM without systemd */
#define _GNU_SOURCE
#include <linux/capability.h>
#include <stdio.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>
int main(int c, char **v)
{
	struct __user_cap_header_struct h = { _LINUX_CAPABILITY_VERSION_3, 0 };
	struct __user_cap_data_struct d[2] = { { 0 } };

	d[1].permitted = d[1].effective = d[1].inheritable = 1u << (CAP_BPF - 32) | 1u << (CAP_PERFMON - 32);
	if (c < 2 || prctl(PR_SET_KEEPCAPS, 1) || setresgid(1000, 1000, 1000) || setresuid(1000, 1000, 1000) ||
	    syscall(SYS_capset, &h, d) || prctl(PR_CAP_AMBIENT, PR_CAP_AMBIENT_RAISE, CAP_BPF, 0, 0) ||
	    prctl(PR_CAP_AMBIENT, PR_CAP_AMBIENT_RAISE, CAP_PERFMON, 0, 0)) {
		perror("as_loader");
		return 2;
	}
	execv(v[1], v + 1);
	return 2;
}
