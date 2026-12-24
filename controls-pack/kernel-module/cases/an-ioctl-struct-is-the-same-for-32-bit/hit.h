#include <linux/ioctl.h>
#include <linux/types.h>
struct set { __u32 id; __u64 len; void *buf; };
struct get { __u32 id; __u64 len; };
#define CASE_SET _IOW(0x99, 1, struct set)
#define CASE_GET _IOR(0x99, 2, struct get)
