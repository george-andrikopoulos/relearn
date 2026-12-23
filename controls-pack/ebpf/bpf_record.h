/* bpf_record.h: for the one header that the .bpf.c file and the loader both include.
 * [R:a-bpf-record-is-defined-once] between BEGIN and END a hidden hole is a compile error, in clang and gcc. */
#ifndef BPF_RECORD_H
#define BPF_RECORD_H
#define BPF_RECORDS_BEGIN _Pragma("GCC diagnostic push") _Pragma("GCC diagnostic error \"-Wpadded\"")
#define BPF_RECORDS_END _Pragma("GCC diagnostic pop")
#define BPF_RECORD_SIZE(type, bytes) _Static_assert(sizeof(type) == (bytes), #type " changed size: update every reader")
#endif
