struct { __uint(type, BPF_MAP_TYPE_HASH); } starts SEC(".maps");

int on_exit(struct pt_regs *ctx)
{
	struct value *v;
	__u32 pid = 1;

	v = map_lookup_elem(&starts, &pid);
	if (!v)
		return 0;
	map_delete_elem(&starts, &pid);
	submit(v->ts);
	return 0;
}
