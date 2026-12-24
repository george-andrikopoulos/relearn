#include <linux/module.h>
struct hdr { u32 len; u16 kind; u16 flags; } __packed;
u32 hdr_len(const struct hdr *h);
u32 hdr_len(const struct hdr *h) { return h->len; }
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a length from the disk");
