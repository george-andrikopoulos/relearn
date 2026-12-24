#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/shrinker.h>
#include <linux/slab.h>
static DEFINE_MUTEX(cache_lock);
static struct shrinker *sh; static void *cached;
static unsigned long count(struct shrinker *s, struct shrink_control *sc) { return cached ? 1 : SHRINK_EMPTY; }
static unsigned long scan(struct shrinker *s, struct shrink_control *sc)
{
	mutex_lock(&cache_lock);
	kfree(cached); cached = NULL;
	mutex_unlock(&cache_lock);
	return 1;
}
static int __init start(void)
{
	sh = shrinker_alloc(0, "case");
	if (!sh) return -ENOMEM;
	sh->count_objects = count; sh->scan_objects = scan;
	shrinker_register(sh);
	/* what a shrinker does when memory is low, for lockdep */
	fs_reclaim_acquire(GFP_KERNEL); mutex_lock(&cache_lock); mutex_unlock(&cache_lock); fs_reclaim_release(GFP_KERNEL);
	mutex_lock(&cache_lock);
	cached = kmalloc(4096, GFP_KERNEL);
	mutex_unlock(&cache_lock);
	return 0;
}
static void __exit stop(void) { shrinker_free(sh); kfree(cached); }
module_init(start); module_exit(stop);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a cache with a shrinker");
