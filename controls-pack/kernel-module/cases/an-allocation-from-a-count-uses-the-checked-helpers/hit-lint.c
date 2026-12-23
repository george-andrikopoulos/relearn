// SPDX-License-Identifier: GPL-2.0
#include <linux/module.h>
#include <linux/slab.h>
#include <linux/vmalloc.h>
struct row { u32 a, b; };
struct row *rows(u32 count, u32 elem);
struct row *rows(u32 count, u32 elem) { return kmalloc(count * elem, GFP_KERNEL); }
struct row *earlier(u32 count, u32 elem);
struct row *earlier(u32 count, u32 elem) { u32 size = count * elem; return vmalloc(size); }
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("case");
