+++
tag = "R:init-unwinds-in-reverse-what-it-did"
title = "Module init undoes, in reverse order, every step that succeeded before the one that failed"
error_class = "Returning an error from module init after some registrations have succeeded, or unwinding them in the wrong order, so that the kernel keeps a device, a file or a callback that points into a module it has just freed"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/process/coding-style.rst, section 7 Centralized exiting of functions, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; extended from commits rtw88 4247a89, 88014fe, 7678cdd, read 2026-12-23; reproduced on a 7.0.14 kernel in a virtual machine, 2026-12-23: without the unwind the second insmod failed with File exists"
status = { kind = "partial", by = "pack-test:init_step.h, init-steps.sh", uncovered = "whether every step of init is written as an INIT_STEP, and whether memory leaks", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. When init returns an error the module is freed at once and exit never runs, so whatever init registered before the failure is left pointing at freed code. Taken from the kernel's coding style, which names the one err bug: a single error label that frees on paths where the object was never allocated."
+++

When init fails, the kernel frees the module without calling its exit function. Every step that
succeeded before the failure must be undone by init itself.

```c
static int __init demo_init(void)
{
	int ret;

	ret = alloc_chrdev_region(&devt, 0, 1, "demo");
	if (ret)
		return ret;
	cls = class_create("demo");
	if (IS_ERR(cls)) {
		ret = PTR_ERR(cls);
		goto err_unregister_region;
	}
	dev = device_create(cls, NULL, devt, NULL, "demo");
	if (IS_ERR(dev)) {
		ret = PTR_ERR(dev);
		goto err_destroy_class;
	}
	return 0;

err_destroy_class:
	class_destroy(cls);
err_unregister_region:
	unregister_chrdev_region(devt, 1);
	return ret;
}
```

* **Give each acquired resource its own label**, named for what it undoes: `err_destroy_class`,
  not `err2`. Jumping to a label then undoes exactly the steps that succeeded.
* **Order the labels as the reverse of the steps.** A failure at step three jumps past the undo of
  step three and runs those of two and one.
* **Make `exit` the same ladder run from the top.** Exit undoes every step in the same reverse
  order. Write the two together, so that a new step gets its line in both.
* **Register with the outside world last.** A device node, a sysfs file or an interrupt handler
  can be reached the moment it exists. Set up everything it uses before creating it.
* **Return the callee's error**, `PTR_ERR` or `ret`, not a fixed `-ENOMEM`. Whoever loads the
  module sees only this number.
* **When a submit call fails, its completion callback never runs.** Whatever the callback would have
  freed is yours again. rtw88 leaked a buffer for each failed USB write (7678cdd).
* **Use the `devm_` helpers inside a driver's probe** where they exist. The driver core then
  undoes each step in reverse when probe fails or the device goes away.

Failure-mode check, for each `goto`: **if this step fails, which earlier steps stay registered with nothing to remove them?**

The Rust form of this, where `Drop` undoes each step, is `[R:a-handle-closes-itself]`.
