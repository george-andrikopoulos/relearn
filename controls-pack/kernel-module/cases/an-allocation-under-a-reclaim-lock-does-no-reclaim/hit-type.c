#include <linux/module.h>
#include <linux/slab.h>
#include "reclaim_lock.h"
static struct reclaim_mutex cache_lock;
static struct shrinker *sh; static void *cached;
static unsigned long count(struct shrinker *s, struct shrink_control *sc) { return cached ? 1 : SHRINK_EMPTY; }
static unsigned long scan(struct shrinker *s, struct shrink_control *sc)
{
	if (!reclaim_trylock(&cache_lock, sc)) return SHRINK_STOP;
	kfree(cached); cached = NULL;
	reclaim_unlock_shrinker(&cache_lock);
	return 1;
}
static int __init start(void)
{
	unsigned int flags;
	reclaim_mutex_init(&cache_lock);
	sh = shrinker_alloc(0, "case");
	if (!sh) return -ENOMEM;
	sh->count_objects = count; sh->scan_objects = scan;
	shrinker_register(sh);
	flags = 0; mutex_lock(&cache_lock);
	cached = kmalloc(4096, GFP_KERNEL);
	reclaim_unlock(&cache_lock, flags);
	return 0;
}
static void __exit stop(void) { shrinker_free(sh); kfree(cached); }
module_init(start); module_exit(stop);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a cache with a shrinker");
