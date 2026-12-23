/* bpf_checked.h: force-include it into every .bpf.c file, before vmlinux.h:
 *     clang --target=bpf -include bpf_checked.h -Werror=unused-result ...
 * It needs no type, and it changes no generated code: each macro wraps the helper of the same name. */
#ifndef BPF_CHECKED_H
#define BPF_CHECKED_H

static inline __attribute__((always_inline, warn_unused_result)) long bpf_must_check(long r) { return r; }

/* [R:a-full-map-refuses-the-update] an update whose result is dropped does not compile.
 * `(void)bpf_map_update_elem(...)` is the written waiver, and a reviewer can search for it. */
#define bpf_map_update_elem(...) bpf_must_check(bpf_map_update_elem(__VA_ARGS__))
#define bpf_map_push_elem(...) bpf_must_check(bpf_map_push_elem(__VA_ARGS__))

/* [R:a-dropped-event-is-counted] the same for the two helpers that copy an event out. */
#define bpf_perf_event_output(...) bpf_must_check(bpf_perf_event_output(__VA_ARGS__))

#ifndef BPF_ISOLATED_CORES
#define bpf_ringbuf_output(...) bpf_must_check(bpf_ringbuf_output(__VA_ARGS__))
#else
/* [R:a-probe-runs-on-the-core-it-traces] build with -DBPF_ISOLATED_CORES when a program can run on a
 * latency-critical core: a submit that may raise irq_work on that core does not compile. */
#define bpf_no_wakeup_(flags) \
	_Static_assert((flags) & 1 /* BPF_RB_NO_WAKEUP */, "submit from an isolated core needs BPF_RB_NO_WAKEUP")
#define bpf_ringbuf_submit(rec, flags) ({ bpf_no_wakeup_(flags); bpf_ringbuf_submit(rec, flags); })
#define bpf_ringbuf_discard(rec, flags) ({ bpf_no_wakeup_(flags); bpf_ringbuf_discard(rec, flags); })
#define bpf_ringbuf_output(map, data, size, flags) \
	bpf_must_check(({ bpf_no_wakeup_(flags); bpf_ringbuf_output(map, data, size, flags); }))
#endif
#endif
