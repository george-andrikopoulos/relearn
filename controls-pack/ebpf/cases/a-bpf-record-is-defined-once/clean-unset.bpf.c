struct event { __u32 pid; char name[16]; __u64 ts; };

int on_exec(struct pt_regs *ctx)
{
	struct event e = {};

	e.pid = 1;
	bpf_probe_read_user_str(&e.name, sizeof(e.name), 0);
	bpf_perf_event_output(ctx, &events, 0, &e, sizeof(e));
	return 0;
}

int on_exit(struct pt_regs *ctx)
{
	struct event e;

	__builtin_memset(&e, 0, sizeof(e));
	bpf_ringbuf_output(&events, &e, sizeof(e), 0);
	return 0;
}
