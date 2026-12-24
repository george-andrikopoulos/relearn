#include <linux/jiffies.h>
#include <linux/module.h>
struct flow { unsigned long used, deadline; };
int flow_late(struct flow *f); int flow_idle(struct flow *a, struct flow *b); void flow_init(struct flow *f); int wait_done(void);
int flow_late(struct flow *f) { return jiffies > f->deadline; }
int flow_idle(struct flow *a, struct flow *b) { return a->used < b->used; }
void flow_init(struct flow *f) { f->deadline = jiffies + HZ; f->used = 0; }
void flow_use(struct flow *f); void flow_use(struct flow *f) { f->used = jiffies; }
int wait_done(void)
{
	unsigned long end = jiffies + HZ, now = jiffies;
	now = jiffies;
	return now >= end;
}
/* WireGuard 66e170c: for five minutes after boot this said "under load". */
static unsigned long last = 0;
int under_load(void); int under_load(void) { return time_is_after_jiffies(last + HZ); }
void loaded(void); void loaded(void) { last = jiffies; }
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("times");
