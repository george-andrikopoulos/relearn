// [R:an-allocation-under-a-reclaim-lock-does-no-reclaim] one file holds the shrinker, its lock, and an allocation under it.
virtual report
@s@ identifier sh, f; expression e; @@
\(struct shrinker sh = { ..., .scan_objects = f, ... };\|struct shrinker sh = { ..., .count_objects = f, ... };\|e->scan_objects = f;\|e->count_objects = f;\|e->evict_inode = f;\)
@l exists@ identifier s.f; expression k; position p; @@
f(...) { ... when any
\(mutex_lock@p\|down_write@p\|down_read@p\)(k)
... when any
}
@masked@ identifier s.f; expression sc; @@
f(...) { <+... sc->gfp_mask ...+> }
@a exists@ expression l.k; position q; @@
\(mutex_lock\|down_write\|down_read\)(k)
... when != \(mutex_unlock\|up_write\|up_read\)(k)
    when != memalloc_nofs_save()
    when != memalloc_noio_save()
\(kmalloc@q\|kzalloc@q\|kcalloc@q\|kmalloc_array@q\|kvmalloc@q\|krealloc@q\|kmem_cache_alloc@q\|vmalloc@q\|vzalloc@q\|kmalloc_obj@q\|kzalloc_obj@q\)(..., GFP_KERNEL, ...)
@script:python depends on report@ p << a.q; f << s.f; @@
coccilib.report.print_report(p[0], "reclaim-lock: GFP_KERNEL under a lock that %s takes in reclaim; allocate before the lock, or mark the region with memalloc_nofs_save" % f)
@script:python depends on report && !masked@ p << l.p; f << s.f; @@
coccilib.report.print_report(p[0], "reclaim-lock: %s waits for a lock and never tests gfp_mask; use a trylock, or stop when __GFP_FS is not set" % f)
