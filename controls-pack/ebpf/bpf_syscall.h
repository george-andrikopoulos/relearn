/* bpf_syscall.h: a system-call number that cannot lose its ABI. [R:a-syscall-number-needs-its-abi]
 * Include it after vmlinux.h, bpf_helpers.h and bpf_core_read.h. Key maps and filters by struct abi_nr. */
#ifndef BPF_SYSCALL_H
#define BPF_SYSCALL_H
enum { ABI_NATIVE = 0, ABI_32 = 1, ABI_X32 = 2 };
struct abi_nr { __u32 abi; __u32 nr; };
#if defined(__TARGET_ARCH_x86)
struct thread_info___abi { __u32 status; } __attribute__((preserve_access_index));
struct task_struct___abi { struct thread_info___abi thread_info; } __attribute__((preserve_access_index));
static __always_inline struct abi_nr abi_nr(__u64 id)
{
	struct task_struct___abi *t = (void *)bpf_get_current_task();
	if (BPF_CORE_READ(t, thread_info.status) & 2)	/* TS_COMPAT: this call came through the 32-bit entry */
		return (struct abi_nr){ ABI_32, (__u32)id };
	return (struct abi_nr){ id & 0x40000000 ? ABI_X32 : ABI_NATIVE, (__u32)id & ~0x40000000U };
}
#elif defined(__TARGET_ARCH_arm64)
struct thread_info___abi { unsigned long flags; } __attribute__((preserve_access_index));
struct task_struct___abi { struct thread_info___abi thread_info; } __attribute__((preserve_access_index));
static __always_inline struct abi_nr abi_nr(__u64 id)	/* not run on arm64 */
{
	struct task_struct___abi *t = (void *)bpf_get_current_task();
	return (struct abi_nr){ BPF_CORE_READ(t, thread_info.flags) >> 22 & 1, (__u32)id };	/* TIF_32BIT */
}
#else
#error "bpf_syscall.h: say how this architecture marks a 32-bit call"
#endif
#endif
