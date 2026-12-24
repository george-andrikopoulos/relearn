+++
tag = "R:a-syscall-number-needs-its-abi"
title = "A system-call number means nothing until you know the ABI of the call"
error_class = "Looking up a system-call number from sys_enter in the 64-bit table without asking whether the call came through the 32-bit entry, so a 32-bit call is reported, filtered or allowed as a different one"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-23"
origin = "codified"
source = "Commits tracee 99a2acab, 41658fb6; falcosecurity/libs a13ad07a, b9051b59; tetragon a5aa77af1, 7a6715b08, diffs read; tracee 29f5ee9d and moby 5a345809bc, messages read -- read 2026-12-23"
status = { kind = "partial", by = "type:bpf_syscall.h, syscall_twins.c + pack-detector:syscall-abi.sh + pack-detector:syscall-abi.sh seccomp", uncovered = "whether each filter has an entry in the 32-bit table too", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Tracee, Falco and Tetragon had each read a 32-bit call as a 64-bit one. The test made the 32-bit call from a 64-bit process in virtual machines on kernels 5.10, 6.1 and 7.0."
+++

x86-64 has two tables of system calls, and one process may use both. A 64-bit program reaches the 32-bit table
with `int $0x80`. So the kind of program does not tell you the kind of call.

```c
SEC("raw_tp/sys_enter")
int enter(struct bpf_raw_tracepoint_args *ctx)
{
        struct task_struct *t = (void *)bpf_get_current_task();
        __u32 compat = BPF_CORE_READ(t, thread_info.status) & 2;      /* TS_COMPAT, x86 */
        long id = ctx->args[1];
```

```text
one 64-bit process calls getpid twice; the same on 5.10, 6.1 and 7.0:
through syscall      id 39   compat 0
through int $0x80    id 20   compat 1        20 is writev in the 64-bit table
```

* **Read the ABI for each call**, not once for each process, and not from the ELF class of the program.
* **Send the ABI with the number**, or map the number to one common name before it leaves the program.
* **Give a filter an entry in both tables.** A list of 64-bit numbers alone leaves the 32-bit door open.
  moby met this with `socketcall`, which hides `socket` behind another number.
* **Cut the arguments of a 32-bit call to 32 bits.** The upper half of the register is not part of them.
  Falco repaired this.
* **Test `arch` first in a seccomp filter**, for the same reason. **Then refuse every number from 0x40000000
  up.** Those are x32 calls, and they come with the same `arch`. A filter that denied 39 let 0x40000027 pass,
  and `getpid` answered.
* **On arm64 use the thread flag `TIF_32BIT`**, since `TS_COMPAT` is x86. This was not run.
* **Test with a call through `int $0x80`** from a 64-bit binary. It needs no 32-bit libraries.

Failure-mode check: **what does this program report when a 64-bit process calls through the 32-bit entry?**

Reading a kernel field so that it works on each kernel is `[R:a-kernel-field-is-read-through-core]`. A structure
that differs between the two ABIs is `[R:an-ioctl-struct-is-the-same-for-32-bit]`.
