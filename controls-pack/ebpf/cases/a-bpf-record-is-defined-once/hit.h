#include "bpf_record.h"
BPF_RECORDS_BEGIN
struct exec_event { __u32 tgid; __u64 start_ns; };	/* four bytes of hole after tgid */
BPF_RECORDS_END
