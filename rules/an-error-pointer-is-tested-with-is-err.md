+++
tag = "R:an-error-pointer-is-tested-with-is-err"
title = "Test a pointer from a function that returns ERR_PTR with IS_ERR, and read that function's failure convention first"
error_class = "Testing the result of a function that reports failure with ERR_PTR against NULL, or one that returns NULL with IS_ERR, so that the error passes as a valid pointer and the next dereference faults at an address just below the top of memory"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "include/linux/err.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and its macros copied into a userspace program built with gcc 13.3.0 under WSL and run, 2026-12-21; nothing was loaded; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; a duplicate debugfs_create_dir returned 0xffffffffffffffef on a 7.0.14 kernel in a virtual machine, 2026-12-23"
status = { kind = "partial", by = "lint:err_ptr_null_test.cocci + lint:the kernel's eno.cocci", uncovered = "whether a function outside the lists, or a result kept in a field, is ERR_PTR or NULL", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. With err.h's definitions, ERR_PTR(-ENOMEM) was 0xfffffffffffffff4: !p was 0, so a NULL test let it through, while IS_ERR was 1 and PTR_ERR gave -12."
+++

An error pointer is not `NULL`. It is the errno, negated, cast to an address in the last 4095
bytes of the address space. A `NULL` test passes it on as a valid pointer.

```text
ERR_PTR(-ENOMEM) = 0xfffffffffffffff4, !p = 0, IS_ERR = 1, PTR_ERR = -12
```

```c
cls = class_create("demo");
if (!cls)                       /* never true: failure is ERR_PTR */
	return -ENOMEM;
if (IS_ERR(cls))                /* the test this function needs */
	return PTR_ERR(cls);
```

* **Read the failure convention of each function you call**, in its kernel-doc or its body.
  `class_create`, `debugfs_create_dir` and `kthread_run` return `ERR_PTR`. `kmalloc` returns
  `NULL`.
* **Test with `IS_ERR` and return `PTR_ERR`**, the callee's own error, unchanged.
* **Use `IS_ERR_OR_NULL` only where the function documents both.** Used as a habit, it hides
  which convention a function really has.
* **Store the pointer only after the test.** A field holding an error pointer is a fault for
  whatever reads it later, such as the exit function.
* **Write your own functions to one convention**, and say which in the kernel-doc `Return:` line.
* **The kernel's own script covers one direction.** `scripts/coccinelle/null/eno.cocci` reports `IS_ERR` on a
  `kmalloc` result. For a `NULL` test on `class_create` write a rule with your own list of functions.
* **Convert an error pointer with `ERR_CAST`** when passing it on as another pointer type.

Failure-mode check, for each returned pointer: **what does this function return when it fails, and does the test on the next line catch that value?**

An error pointer is a sentinel the kernel API imposes on C: the general case is `[R:no-sentinel-values]`.
