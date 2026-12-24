#include <linux/module.h>
/* each frame passes the limit of one frame; the three together do not, and walk() has no limit at all */
static noinline int c3(char *in) { char b[800]; memcpy(b, in, sizeof(b)); barrier_data(b); return b[3]; }
static noinline int c2(char *in) { char b[800]; memcpy(b, in, sizeof(b)); barrier_data(b); return c3(b) + b[1]; }
static noinline int c1(char *in) { char b[800]; memcpy(b, in, sizeof(b)); barrier_data(b); return c2(b) + b[2]; }
struct node { struct node *next; int v; };
static noinline int walk(struct node *n) { char b[64]; memset(b, n->v, sizeof(b)); barrier_data(b); return n->next ? walk(n->next) + b[1] : 0; }
static char in[800]; static struct node head;
static int __init start(void) { return (c1(in) + walk(&head)) ? -EINVAL : 0; }
module_init(start);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a deep chain");
