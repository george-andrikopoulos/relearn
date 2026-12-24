#include <linux/module.h>
#include "jiffies_stamp.h"
int earlier(struct jstamp a, struct jstamp b);
int earlier(struct jstamp a, struct jstamp b) { return a < b; }
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("times");
