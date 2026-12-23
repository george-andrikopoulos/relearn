#include <stdio.h>
#include <linux/types.h>
struct exec_event { __u32 tgid; __u32 ppid; __u32 reserved; __u64 start_ns; };	/* a second definition that moved on */
int main(void) { struct exec_event e = {0}; printf("%llu\n", e.start_ns); return 0; }
