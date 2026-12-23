#include "bpf_record.h"
BPF_RECORDS_BEGIN
struct exec_event { __u32 tgid; __u32 reserved; __u64 start_ns; };
BPF_RECORDS_END
BPF_RECORD_SIZE(struct exec_event, 16);
