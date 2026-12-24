#include <linux/module.h>
#include "jiffies_stamp.h"
struct flow { struct jstamp used, deadline; unsigned long start; };
int flow_late(struct flow *f); int flow_idle(struct flow *f); void flow_init(struct flow *f); int flow_slow(struct flow *f);
int flow_late(struct flow *f) { return jstamp_passed(f->deadline); }
int flow_idle(struct flow *f) { return jstamp_older_than_ms(f->used, 1000); }
void flow_init(struct flow *f) { f->deadline = jstamp_in_ms(1000); f->used = JSTAMP_NEVER; f->start = jiffies; }
int flow_slow(struct flow *f) { return jiffies - f->start > HZ; }
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("times");
