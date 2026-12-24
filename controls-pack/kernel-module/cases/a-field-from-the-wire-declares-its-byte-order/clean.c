#include <linux/module.h>
struct hdr { __le32 len; __le16 kind; __le16 flags; } __packed;
u32 hdr_len(const struct hdr *h);
u32 hdr_len(const struct hdr *h) { return le32_to_cpu(h->len); }
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("a length from the disk");
