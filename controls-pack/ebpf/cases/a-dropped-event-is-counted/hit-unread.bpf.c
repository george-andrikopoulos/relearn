int on_exec(struct pt_regs *ctx)
{
	struct event e = {};

	bpf_ringbuf_output(&events, &e, sizeof(e), 0);
	return 0;
}
