+++
tag = "R:every-return-gives-back-the-lock"
title = "Release the lock on every way out of the function"
error_class = "Adding an early return between lock and unlock, so on an error the function leaves with the lock held and the next caller sleeps for ever"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits zfs e53e60c0b, 436731276; rtw88 a48878b; lustre 4da7aead9; falcosecurity/libs 4596f08f, diffs read; lustre e8361646e, message read -- read 2026-12-23"
status = { kind = "partial", by = "compiler:CONTEXT_ANALYSIS, held on every path + lint:smatch inconsistent returns", uncovered = "whether a reference count, or a lock that a called function took, is given back", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. ZFS, rtw88, Lustre and the Falco driver had each left a function with a lock held. The example ran on a 7.0.14 debug kernel in a virtual machine."
+++

The error branch is the one that no test takes. It returns the right code, and the function works. The next
caller hangs, in another place and at another time.

```c
mutex_lock(&tbl_lock);
if (id > 8)
        return -EINVAL;                /* the lock is still held */
mutex_unlock(&tbl_lock);

guard(mutex)(&tbl_lock);               /* <linux/cleanup.h>: released on every way out */
if (id > 8)
        return -EINVAL;
```

```text
first form:   the caller got EINVAL; the second caller was in state D
              lockdep: WARNING: lock held when returning to user space!  1 lock held by io/108: (tbl_lock)
              smatch:  bad_find() warn: inconsistent returns 'global &tbl_lock'
              gcc W=1: nothing
second form:  nothing
```

* **Use `guard(mutex)(&lock)`** where the kernel has `linux/cleanup.h`, which came in 6.5. `scoped_guard`
  holds it for one block.
* **On older kernels leave through one label**: `ret = -EINVAL; goto out;`, with the unlock at `out`.
* **Do not mix `guard` and `goto` in one function.** Choose one.
* **When you add a `return`, a `goto` or a `break`, look for the lock above it.** A macro may hide a return.
* **Run smatch in CI.** It finds this without running the code, where the compiler is silent.
* **Make each error branch happen once on a debug kernel.** Lockdep speaks only for the paths that ran.
* **The same holds for `rcu_read_lock`, `preempt_disable` and a reference count.**

Failure-mode check: **for each return in this function, which line gave back the lock?**

Undoing the steps of `init` is `[R:init-unwinds-in-reverse-what-it-did]`.
