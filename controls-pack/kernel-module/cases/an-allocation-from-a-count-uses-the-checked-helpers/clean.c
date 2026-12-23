// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include "alloc_checked.h"
struct row { u32 a, b; };
struct table { u32 n; struct row rows[]; };
void *fixed(void);
void *fixed(void) { return kzalloc(sizeof(struct table), GFP_KERNEL); }
struct row *rows(u32 count);
struct row *rows(u32 count) { return kmalloc_array(count, sizeof(struct row), GFP_KERNEL); }
struct table *table(u32 count);
struct table *table(u32 count) { struct table *t; return kzalloc_bytes(alloc_bytes(struct_size(t, rows, count)), GFP_KERNEL); }
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
