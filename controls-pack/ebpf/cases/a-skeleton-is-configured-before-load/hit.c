#include "probe.skel.h"
int start(unsigned tgid)
{
	struct probe_bpf *skel = probe_bpf__open();

	if (!skel || probe_bpf__load(skel))
		return 1;
	skel->rodata->target_tgid = tgid;
	return probe_bpf__attach(skel);
}
