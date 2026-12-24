struct event { __u32 pid; char name[16]; __u64 ts; };

int on_exec(struct pt_regs *ctx)
{
	struct event e;

	e.pid = 1;
	bpf_probe_read_user_str(&e.name, sizeof(e.name), 0);
	bpf_perf_event_output(ctx, &events, 0, &e, sizeof(e));
	return 0;
}
