int on_exec(struct pt_regs *ctx)
{
	struct event e = {};

	if (bpf_ringbuf_output(&events, &e, sizeof(e), 0))
		count_lost();
	return 0;
}
