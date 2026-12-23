/* alloc_checked.h: include it after <linux/slab.h> and <linux/vmalloc.h> in every .c file of the module.
 * [R:an-allocation-from-a-count-uses-the-checked-helpers] a run-time size handed to a raw allocator does not
 * compile. Use kmalloc_array, kcalloc, struct_size, kmalloc_objs, kmemdup, or name the exception with
 * alloc_bytes(n) where n is one number and not a product. */
#ifndef ALLOC_CHECKED_H
#define ALLOC_CHECKED_H
#include <linux/build_bug.h>
#include <linux/slab.h>
#include <linux/vmalloc.h>
struct alloc_bytes { size_t n; };
#define alloc_bytes(size) ((struct alloc_bytes){ (size) })
#define alloc_size_(size) ({ \
	BUILD_BUG_ON_MSG(!__builtin_constant_p(size), "run-time allocation size: use kmalloc_array, struct_size or kmalloc_objs"); \
	(size); })
#undef kmalloc
#undef kzalloc
#undef kvmalloc
#undef kvzalloc
#undef vmalloc
#undef vzalloc
#define kmalloc(size, gfp) kmalloc_noprof(alloc_size_(size), gfp)
#define kzalloc(size, gfp) kzalloc_noprof(alloc_size_(size), gfp)
#define kvmalloc(size, gfp) kvmalloc_array(1, alloc_size_(size), gfp)
#define kvzalloc(size, gfp) kvcalloc(1, alloc_size_(size), gfp)
#define vmalloc(size) vmalloc_noprof(alloc_size_(size))
#define vzalloc(size) vzalloc_noprof(alloc_size_(size))
#define kmalloc_bytes(bytes, gfp) kmalloc_array(1, (bytes).n, gfp)
#define kzalloc_bytes(bytes, gfp) kcalloc(1, (bytes).n, gfp)
#endif
