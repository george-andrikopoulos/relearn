#include <linux/types.h>
#include <stdio.h>
#include "bpf_clock.h"
struct event { __u32 pid; __u32 cpu; struct boot_ns at; };
void print(const struct event *e) { printf("%u %llu\n", e->pid, wall_ns(e->at, boot_offset_now())); }
