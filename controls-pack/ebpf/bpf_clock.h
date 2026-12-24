/* bpf_clock.h: a stamp carries its clock in its type, in the program and in the loader.
 * [R:a-bpf-timestamp-names-its-clock]  Include it after the libbpf headers, on both sides. */
#ifndef BPF_CLOCK_H
#define BPF_CLOCK_H
struct boot_ns { __u64 ns; };	/* goes on during suspend: for a time of day, or beside /proc/PID/stat */
struct mono_ns { __u64 ns; };	/* stops during suspend: for a duration */
#ifdef __bpf__
static __always_inline struct boot_ns boot_now(void) { return (struct boot_ns){ bpf_ktime_get_boot_ns() }; }	/* from 5.8 */
static __always_inline struct mono_ns mono_now(void) { return (struct mono_ns){ bpf_ktime_get_ns() }; }
static __always_inline __u64 mono_since(struct mono_ns start) { return bpf_ktime_get_ns() - start.ns; }
#pragma GCC poison bpf_ktime_get_ns bpf_ktime_get_boot_ns
#else
#include <time.h>
struct boot_offset { __s64 ns; };	/* take it again from time to time: NTP moves the wall clock */
static inline __s64 clock_ns(clockid_t c) { struct timespec t; clock_gettime(c, &t); return t.tv_sec * 1000000000LL + t.tv_nsec; }
static inline struct boot_offset boot_offset_now(void) { return (struct boot_offset){ clock_ns(CLOCK_REALTIME) - clock_ns(CLOCK_BOOTTIME) }; }
static inline __u64 wall_ns(struct boot_ns t, struct boot_offset o) { return t.ns + o.ns; }
#endif
#endif
