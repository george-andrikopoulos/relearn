/* reclaim_lock.h: a mutex that a shrinker, an evict or a writeback path also takes. Its type keeps mutex_lock() away.
 * [R:an-allocation-under-a-reclaim-lock-does-no-reclaim] Every allocation under it runs without file-system reclaim, and
 * lockdep learns at start that reclaim takes it, so a debug kernel reports a nested mistake with no memory pressure. */
#ifndef RECLAIM_LOCK_H
#define RECLAIM_LOCK_H
#include <linux/mutex.h>
#include <linux/sched/mm.h>
#include <linux/shrinker.h>
struct reclaim_mutex { struct mutex m; };
#define reclaim_mutex_init(l) do { \
	mutex_init(&(l)->m); fs_reclaim_acquire(GFP_KERNEL); mutex_lock(&(l)->m); mutex_unlock(&(l)->m); fs_reclaim_release(GFP_KERNEL); } while (0)
static inline unsigned int __must_check reclaim_lock(struct reclaim_mutex *l) { mutex_lock(&l->m); return memalloc_nofs_save(); }
static inline void reclaim_unlock(struct reclaim_mutex *l, unsigned int flags) { memalloc_nofs_restore(flags); mutex_unlock(&l->m); }
/* in scan_objects and count_objects: false means SHRINK_STOP or 0. It never waits, and never runs under reclaim_lock() */
static inline bool __must_check reclaim_trylock(struct reclaim_mutex *l, const struct shrink_control *sc) { return (sc->gfp_mask & __GFP_FS) && mutex_trylock(&l->m); }
static inline void reclaim_unlock_shrinker(struct reclaim_mutex *l) { mutex_unlock(&l->m); }
#endif
