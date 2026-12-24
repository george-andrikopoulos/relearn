#include <linux/module.h>
#include <linux/slab.h>
struct cfg { char name[64]; u32 nid[600]; };
static noinline int fill(struct cfg *c) { memset(c, 1, sizeof(*c)); return c->nid[5] == 0; }
static int __init start(void)
{
	struct cfg *c __free(kfree) = kmalloc(sizeof(*c), GFP_KERNEL);
	return c ? fill(c) : -ENOMEM;
}
module_init(start);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("the same, on the heap");
