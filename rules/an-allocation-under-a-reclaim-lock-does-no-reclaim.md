+++
tag = "R:an-allocation-under-a-reclaim-lock-does-no-reclaim"
title = "Allocate without file-system reclaim under a lock that reclaim can take"
error_class = "Calling kmalloc with GFP_KERNEL while holding a lock that a shrinker, an evict or a writeback path also takes, so low memory makes the allocation wait for the lock its own thread holds"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits zfs 1e9231ada, 0f8a1105e; lustre e6360b7a1, 7ebc1fce1; linux-exfat-oot 3071e02, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "type:reclaim_lock.h + lint:reclaim_lock.cocci + pack-test:debug kernel in a VM", uncovered = "whether someone noticed that reclaim takes this lock, in another file", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. ZFS, Lustre and exFAT had each repaired a deadlock of this kind. Lockdep on a 7.0.14 debug kernel in a virtual machine reported the example without any memory pressure. Under real pressure a shrinker without a test of the mask still ran in the thread that held the lock."
+++

When memory is low, `GFP_KERNEL` frees some before it returns: it runs shrinkers and evicts inodes, in your own
thread. If those need the lock that you hold, the thread waits for itself.

```c
mutex_lock(&cache_lock);                      /* the shrinker takes this one too */
p = kmalloc(4096, GFP_KERNEL);                /* may run the shrinker */

mutex_lock(&cache_lock);
flags = memalloc_nofs_save();
p = kmalloc(4096, GFP_KERNEL);                /* reclaim still runs, now without __GFP_FS */
memalloc_nofs_restore(flags);

if (!(sc->gfp_mask & __GFP_FS))               /* the shrinker needs this, or the second form hangs too */
        return SHRINK_STOP;
```

```text
lockdep, first form:   WARNING: possible circular locking dependency detected
                       fs_reclaim ... cache_lock ... *** DEADLOCK ***
second form:           silent
```

* **Allocate before you take the lock.** Then the question does not arise.
* **Test `sc->gfp_mask` in your shrinker, or take the lock there with `mutex_trylock`.** The mark does not stop
  shrinkers, it only tells them. On 7.0.14, with memory full and the region marked, a shrinker without the test
  ran 23 times in the thread that held the lock. Lockdep is silent about that, because it trusts the mask.
* **Mark the region, not the call**: `memalloc_nofs_save` in a file system, `memalloc_noio_save` in a block
  driver. It also covers what the functions you call allocate. A `GFP_NOFS` on one call does not.
* **Mark the threads and callbacks that reclaim itself needs**, such as writeback workers.
* **Teach lockdep the shrinker's lock at start.** The shrinker may never run in your tests. The example did
  this:

  ```c
  fs_reclaim_acquire(GFP_KERNEL);
  mutex_lock(&cache_lock);
  mutex_unlock(&cache_lock);
  fs_reclaim_release(GFP_KERNEL);
  ```

* **Do not write `GFP_NOFS` everywhere to be safe.** It fails more often when memory is low.
* **Set `WQ_MEM_RECLAIM` on a workqueue that reclaim waits for.** This was not run.

Failure-mode check: **if this allocation had to free memory first, which locks would it need?**

Allocating where sleep is not allowed at all is `[R:nothing-sleeps-in-atomic-context]`. The kernel that reports
this is `[R:a-module-is-tested-on-a-debug-kernel]`.
