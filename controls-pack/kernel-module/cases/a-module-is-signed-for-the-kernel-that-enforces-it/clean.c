// The same module. run.sh signs it with a key made for the run, which module-gate.sh --signed accepts and the
// enforcing kernel does not: load-enforced.sh is given SIGNED_KO, a module that the kernel's own build signed.
// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
