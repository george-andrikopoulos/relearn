#include "probe.skel.h"
int start(unsigned tgid)
{
	struct probe_bpf *skel = probe_bpf__open();

	if (!skel)
		return 1;
	skel->rodata->target_tgid = tgid;
	if (probe_bpf__load(skel))
		return 1;
	skel->bss->enabled = 1;		/* .bss may change while it runs */
	return probe_bpf__attach(skel);
}
