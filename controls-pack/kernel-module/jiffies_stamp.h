/* jiffies_stamp.h: a time in jiffies that cannot be compared with < and that says "never" without the number 0.
 * [R:jiffies-are-compared-with-time-after]  Right for times within half the range: 24 days at HZ 1000 on 32 bits. */
#ifndef JIFFIES_STAMP_H
#define JIFFIES_STAMP_H
#include <linux/jiffies.h>
#include <linux/types.h>
struct jstamp { unsigned long at; bool set; };
#define JSTAMP_NEVER ((struct jstamp){ 0, false })
static inline struct jstamp jstamp_now(void) { return (struct jstamp){ jiffies, true }; }
static inline struct jstamp jstamp_in_ms(unsigned int ms) { return (struct jstamp){ jiffies + msecs_to_jiffies(ms), true }; }
/* a deadline that was never set has not passed; an event that never happened is older than any age */
static inline bool jstamp_passed(struct jstamp deadline) { return deadline.set && time_after_eq(jiffies, deadline.at); }
static inline bool jstamp_older_than_ms(struct jstamp event, unsigned int ms) { return !event.set || time_after(jiffies, event.at + msecs_to_jiffies(ms)); }
#endif
