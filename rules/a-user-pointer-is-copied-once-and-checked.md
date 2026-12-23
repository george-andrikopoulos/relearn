+++
tag = "R:a-user-pointer-is-copied-once-and-checked"
title = "Copy user memory in once with copy_from_user, and return -EFAULT when any byte was not copied"
error_class = "Dereferencing a __user pointer directly, returning copy_from_user's count of bytes not copied as if it were an error code, or reading the same user memory twice, so that a fault, a positive return or a second thread changing the value between the reads gets past the check"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "include/linux/uaccess.h and include/linux/compiler_types.h (where, for sparse, __user is noderef and address_space(__user)) in Ubuntu linux-headers-6.8.0-155-generic; Linux Documentation/kernel-hacking/locking.rst and Documentation/dev-tools/sparse.rst at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; run on a 7.0.14 debug kernel in a virtual machine, with sparse built from git and smatch, 2026-12-23"
status = { kind = "partial", by = "lint:sparse noderef + lint:user_copy.cocci twice + lint:user_copy.cocci return", uncovered = "whether two functions read the same user memory", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. In 6.8.0-155-generic, copy_from_user and copy_to_user are declared unsigned long __must_check and return n, the number of bytes left uncopied: 0 is success, and any other value is a positive count, never a negative errno."
+++

`copy_from_user` returns how many bytes it could not copy. A handler that returns that number
reports a partial copy to user space as a positive success.

```c
static long demo_ioctl(struct file *f, unsigned int cmd, unsigned long arg)
{
	struct demo_req req;

	if (copy_from_user(&req, (void __user *)arg, sizeof(req)))
		return -EFAULT;            /* not: return copy_from_user(...) */
	if (req.len > DEMO_MAX_LEN)        /* check the kernel copy, never the user one */
		return -EINVAL;
	return demo_run(f->private_data, &req);
}
```

* **Never dereference a `__user` pointer.** Use `copy_from_user`, `copy_to_user`, `get_user` or
  `put_user`, which check the address and survive a fault.
* **Turn any nonzero return into `-EFAULT`.** The return value is a count of bytes, never an
  error code.
* **Copy once, then check and use the kernel copy.** Reading a length from user memory, checking
  it, and reading it again lets another thread change it between the two reads.
* **Copy outside any spinlock.** A user copy can fault a page in, and that can sleep
  (`[R:nothing-sleeps-in-atomic-context]`).
* **Mark every user pointer `__user` and run `make C=1`.** Sparse then reports a user pointer
  used as a kernel one. The compiler alone does not. A cast from the `unsigned long` of an ioctl hides it:
  `*(u32 *)arg` gave no report, so cast to a `__user` type first.
* **Read the build log for `sparse is not available or not up to date`.** The 7.0 tree refused the sparse 0.6.4
  that Ubuntu ships, checked nothing, and the build ended with status 0.
* **Size the copy from the kernel type**, `sizeof(req)`, never from a length the user passed.

Failure-mode check, for each user pointer: **between the copy and the last use, can user space change the value this code checked?**

Checking the kernel copy and nothing else is `[R:parse-dont-validate]` at the user boundary.
