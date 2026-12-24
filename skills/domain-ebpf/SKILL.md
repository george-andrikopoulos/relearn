---
name: domain-ebpf
description: "Engineering discipline for working in ebpf. Covers: a probe runs on the core it traces; a verifier rejection is read at its instruction; a bounds check is on the register it guards; a bpf loader holds cap bpf not root; a bpf program lives as long as its last reference; a bpf program loads on every kernel it ships to; a bpf record is defined once; a bpf timestamp names its clock; a dropped event is counted; a full map refuses the update; a kernel field is read through core; a kfunc is probed on the running kernel; a kprobe names a symbol the compiler chose; a map walk is not a snapshot; a packet header may not be in the linear part; a per cpu buffer has one user at a time; a shared bpf counter is per cpu or atomic; a skeleton is configured before load; a syscall number needs its abi"
---

# domain: ebpf rules

## A bounds check counts only on the register the access uses [R:a-bounds-check-is-on-the-register-it-guards]

> Partly held by pack-test:load-matrix.sh where the controls pack is installed; whether every kernel and compiler it ships with is in the load matrix is held by this instruction alone, and without the pack so is the whole rule.

> Written down from libbpf src/bpf_helpers.h, the comment on barrier_var, at master; Linux kernel documentation, BPF > eBPF verifier (register value tracking) -- read 2026-12-21; compiled with clang 18 to 22 at -mcpu v2, v3 and v4 and loaded in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23, which corrected the place of the barrier; extended from commits tetragon 7faff8272; falcosecurity/libs 00916225, read 2026-12-23.

The verifier tracks bounds per register, not per C variable. The compiler is free to check one copy
of a value and index with another, or to check the 32-bit value and index with its 64-bit
extension. The C is correct, but the verifier sees no bound on the register the access uses.

```c
__u32 i = e->slot;                /* from the event: unbounded */
barrier_var(i);                   /* the compiler can no longer widen or split i after this */
if (i >= MAX_SLOTS)
        return 0;
struct slot *s = &slots[i];
```

* **Check the bound immediately before the access, on the same variable.** Code between the two
  gives the compiler room to split them.
* **Put `barrier_var(v)` before the check**, when the verifier still reports the bound lost. After the check
  it does harm to a 32-bit value: the compiler must widen `v` again, and the two shifts that do so lose
  the bound. With `-mcpu=v2`, the default of clang 18 and 19, all six kernels tried refused that form
  (`unbounded memory access`). With the barrier first, all six accepted it.
* **Use a 64-bit type for an index.** Mixing widths is the case the libbpf comment names. The barrier then
  works in either place.
* **Name `-mcpu` in the build.** The default is v3 from clang 20, and the same source gives other code.
* **Mask with `& (N - 1)` where `N` is a power of two.** A mask bounds the value in the same
  instruction that produces it.
* **Where the compiler drops your mask, write it in inline assembly**, on the line before the access. It had
  proved the mask useless from facts the verifier does not have. Tetragon had to do this (7faff8272).
* **Re-run the load after every clang upgrade**, because the same source can compile differently.

Failure-mode check: **is the bounds check on the very register the access uses, or on a copy the
compiler was free to make?**

How to find which register lost its bound is `[R:a-verifier-rejection-is-read-at-its-instruction]`.

## A BPF loader holds CAP_BPF and the one capability its program type needs, never root [R:a-bpf-loader-holds-cap-bpf-not-root]

> Partly held by pack-test:bpf_loader_guard.h where the controls pack is installed; whether the loader includes the guard, and which other capabilities it holds is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel kernel/bpf/syscall.c at master (bpf_token_capable checks for CAP_BPF, CAP_NET_ADMIN on networking program types, CAP_PERFMON on tracing types); include/uapi/linux/capability.h; LWN 965141, BPF token merged in the 6.9 merge window after the 6.8 attempt was reverted -- read 2026-12-21. The sysctl, the config and the capability numbers were read on this machine; no capability was granted; run as uid 1000 in virtual machines on kernels 6.1 and 7.0, 2026-12-23; extended from commits beyla 1d150a30, read 2026-12-23.

Since 5.8, loading a BPF program needs `CAP_BPF`, plus `CAP_PERFMON` for tracing or `CAP_NET_ADMIN`
for networking. Root grants those and everything else. A tracing program can read any kernel memory,
so even the narrow set is a grant over the whole host.

```ini
# systemd unit for a tracing loader; not run here
User=bpfloader
AmbientCapabilities=CAP_BPF CAP_PERFMON
CapabilityBoundingSet=CAP_BPF CAP_PERFMON
```

* **Grant `CAP_BPF` with `CAP_PERFMON` for tracing, or with `CAP_NET_ADMIN` for networking.** Grant
  neither `CAP_SYS_ADMIN` nor root.
* **Give the loader read access to tracefs if it attaches to `tracepoint/...`.** The attach reads the event's
  id from a file there, and the default is root only. `raw_tp`, `tp_btf`, fentry and kprobe attached
  with the two capabilities alone.
* **Treat that grant as read access to all kernel memory.** `bpf_probe_read_kernel` reads any
  address, so review the loader as you would a root process.
* **Grant nothing to a container that it can use on the host.** BPF has no namespace: a program
  loaded in a container sees the whole host. On 6.9 and later, a privileged parent can delegate a
  BPF token, limited to the commands and types the container needs.
* **Drop the capabilities after load.** The attached program and its links keep running without
  them.
* **Keep `kernel.unprivileged_bpf_disabled` at its default of 2**, or set it to 1.

Failure-mode check: **if this loader were compromised, what could it read, and on which host?**

The general rule is `[R:a-grant-is-derived-from-use]`. This one names the BPF capabilities it
derives.

## A BPF program stays attached as long as its last reference, so its lifetime is chosen [R:a-bpf-program-lives-as-long-as-its-last-reference]

> Partly held by pack-test:bpf_leftovers.c + lint:attach_without_link.cocci where the controls pack is installed; whether a pinned link is removed with its service, on a path no test stops is held by this instruction alone, and without the pack so is the whole rule.

> Written down from libbpf src/libbpf.h at master (bpf_link__pin, bpf_link__unpin: 'decrements link's in-kernel reference count'; bpf_program__attach_xdp beside the netlink bpf_xdp_attach) -- read 2026-12-21. The bpffs mount was checked on this machine; nothing was attached or pinned.

The kernel keeps a program attached while something refers to it. With a `bpf_link`, that is the
loader's file descriptor or a pin. With a legacy netlink attach, it is the interface itself. One
detaches when a process crashes. The other survives an uninstall.

```c
struct bpf_link *l = bpf_program__attach(skel->progs.on_exec);
/* attached until the last reference to l goes: this fd, or a pin */
bpf_link__pin(l, "/sys/fs/bpf/acme/on_exec");   /* now it outlives the loader */
```

* **Attach through a `bpf_link`**, with `bpf_program__attach_xdp` and its kin rather than the
  netlink calls. A link ends with its last reference.
* **Pin only what must outlive the loader**, under one bpffs directory per service, and unpin it
  when the service is stopped for good.
* **Mount bpffs before you pin.** Most systemd hosts mount it at `/sys/fs/bpf`, but a container or
  a minimal VM may not.
* **Compare `bpftool link show` and `bpftool prog show` with what the service expects** at start
  and after uninstall. A program left attached keeps costing on every event.

Failure-mode check: **after this service is stopped or removed, which of its programs are still
attached, and what removes them?**

The owner type for the file descriptor itself is `[R:a-handle-closes-itself]`.

## A BPF program is loaded in CI on every kernel it ships to, because each kernel verifies it again [R:a-bpf-program-loads-on-every-kernel-it-ships-to]

> Partly held by pack-test:load-matrix.sh where the controls pack is installed; whether the list of kernels holds every kernel it ships to is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel include/linux/bpf.h at master (BPF_COMPLEXITY_LIMIT_INSNS 1000000); Linux kernel documentation, BPF > eBPF verifier; virtme-ng README at main (vng -r <version> -- <command>) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine; veristat ca3717b and the two 5.10 traps run in virtual machines on kernels 5.10 to 7.0, 2026-12-23.

The verifier is part of the kernel, not the toolchain, so each kernel decides again whether the
object is safe. Its precision, its limits and the helpers it allows all change between releases.
Compiling proves only that clang accepted the code.

```sh
# not run here. Boot each kernel the product supports and load the real object
for k in v5.15 v6.1 v6.6 v6.12; do
        vng -r "$k" -- ./loader --load-and-exit || exit 1
done
```

* **Load the shipped object in CI on each supported kernel**: the oldest, each distribution's LTS
  and the newest. Load it the way production does, with the same loader and options.
* **Track the processed-instruction count with `veristat`** per program and kernel, and fail the
  build when it nears the limit. `veristat -o csv` keeps a result, and `-C old.csv new.csv` compares two.
  It exited 0 also for a program that the verifier refused, so your script must read the `verdict` column.
* **Know two traps of 5.10.** An atomic whose result is used (`old = __sync_fetch_and_add(...)`) needs
  5.12: 5.10 answered "BPF_STX uses reserved fields". And 5.10 charges maps to `RLIMIT_MEMLOCK`: a map of 1 MB
  under a limit of 64 KB gave "Operation not permitted", which looks like a missing capability. 6.6, 6.12 and
  7.0 made the same map. Let libbpf raise the limit, or raise it yourself.
* **Pin the clang version, and run the matrix again after any change to it.** A new optimisation
  can produce code the verifier no longer accepts.
* **Run the matrix on each architecture you ship.** JIT and trampoline support differ between
  x86-64 and arm64.

Failure-mode check: **on which kernels did this exact object load, and is the oldest one you ship to
among them?**

The general form is `[R:verify-through-production-path]`, and the same argument on hardware is
`[R:verify-ordering-on-the-weakest-target]`.

## A record that crosses between a BPF program and user space is defined once, for both sides [R:a-bpf-record-is-defined-once]

> Partly held by pack-detector:record-layout.sh + compiler:bpf_record.h + lint:record_unset.cocci where the controls pack is installed; whether a loader in Rust or Go, or a struct under another name, has the same layout is held by this instruction alone, and without the pack so is the whole rule.

> Written down from aya-rs/aya-template at main: the {{project-name}}-common crate (#![no_std], #[repr(C)], unsafe impl aya::Pod behind the user feature) shared by the -ebpf and user crates -- read 2026-12-21. Not built: the BPF target needs bpf-linker, absent on this machine; extended from commits bcc d3b8def9, c2d8f9b4; tetragon d86c94244, read 2026-12-23; the padding claims run in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23.

The kernel hands user space a byte array, and nothing checks it against the struct the reader uses.
Two copies of one struct can drift with no build error, and the reader then decodes garbage.

```rust
// acme-common/src/lib.rs: the one definition, used by both crates
#![no_std]

#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExecEvent {
    pub tgid: u32,
    pub _pad: u32,          // explicit, and written as zero by the program
    pub start_ns: u64,
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for ExecEvent {}
```

* **Put the type in one crate or one header that both sides include.** In C, that is a header
  shared by the `.bpf.c` file and the loader. In aya, it is the `-common` crate.
* **Use fixed-width fields only.** A `long` is 64 bits in BPF and can be 32 bits in user space.
* **Write padding as named fields, and zero them in the program.** A padding byte left unwritten
  sends kernel stack contents to user space.
* **Do not wait for the verifier to find a hole.** Up to 6.1 it refused a record with unwritten padding
  (`invalid indirect read from stack`). From 6.6 it accepts one from a privileged loader, and on 7.0 the
  padding held bytes of a kernel address.
* **Start with `struct ... val = {};` and read text with `bpf_probe_read_kernel_str`.** The plain helper
  copies the full length, past the end of a short string. Two bcc tools sent kernel pointers to user
  space this way, one for each reason.
* **Copy a map value before you delete its entry.** The slot is reused at once, and Tetragon then read
  another thread's data.
* **Assert the size on both sides**, with `_Static_assert` in C or `const _: () = assert!(..)` in
  Rust, so a drift fails the build.

Failure-mode check: **if a field is added to this record on one side only, what fails: the build, or
the reading?**

The layout itself is `[R:a-foreign-type-states-its-layout]`. This rule adds that it has one source.

## A BPF timestamp is converted with the clock that made it [R:a-bpf-timestamp-names-its-clock]

> Partly held by type:bpf_clock.h in the program + lint:mono_stamp_out.cocci where the controls pack is installed; whether a stamp that a map carries, or a loader outside C reads, is converted with its own clock is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits opentelemetry-ebpf-profiler f6c6dbd; falcosecurity/libs 941b051e; bpftrace e0a7b05f; tetragon 89fee27bc, diffs read; falcosecurity/libs d66ddf9a, tetragon 5f637de6d and tracee f5cb740e, messages read -- read 2026-12-23.

`bpf_ktime_get_ns` is CLOCK_MONOTONIC, which stops while the machine sleeps. `bpf_ktime_get_boot_ns` is
CLOCK_BOOTTIME, which does not. The two agree on a server that never sleeps, so the mistake passes its tests.

```text
a virtual machine, an 8 s suspend, the BPF stamp added to the boot time:
kernel   ktime_get_ns   ktime_get_boot_ns   event dated with ktime_get_ns   with ktime_get_boot_ns
5.10         3.2 s            10.7 s               7.4 s too early                 0.0 s
6.1          4.0 s            11.8 s               7.8 s too early                 0.0 s
7.0          3.4 s            10.9 s               7.6 s too early                 0.0 s
```

* **Use `bpf_ktime_get_boot_ns` for a stamp that will become wall time**, or that is compared with the start
  time in `/proc/PID/stat` or with `start_boottime`. The field `start_time` of a task is monotonic. The kernel
  has the helper from 5.8.
* **Convert with the same clock in user space.** The offset is `CLOCK_REALTIME - CLOCK_BOOTTIME`, both read
  with `clock_gettime`. For a monotonic stamp it is `CLOCK_REALTIME - CLOCK_MONOTONIC`.
* **Take the offset again from time to time.** NTP moves CLOCK_REALTIME, and a suspend holds CLOCK_MONOTONIC
  back.
* **Do not take the boot time from `btime` in `/proc/stat`.** It has whole seconds only. Falco replaced it.
* **Use `bpf_ktime_get_ns` for a duration**, when sleep should not count.
* **Use one clock in all programs of one tool.** In Tetragon, programs on one host disagreed.
* **Put the clock in the field name**: `boot_ns`, `mono_ns`. A bare `ts` lets the reader guess.

Failure-mode check: **if the machine slept for an hour before this event, what time would the report show?**

A map or record shared by two programs is `[R:a-bpf-record-is-defined-once]`.

## An event the ring buffer could not take is counted, never lost in silence [R:a-dropped-event-is-counted]

> Partly held by compiler:bpf_checked.h + lint:drop_uncounted.cocci where the controls pack is installed; whether a drop that is counted reaches the person who reads the data is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel documentation, BPF > BPF ring buffer, Motivation and Semantics and APIs; kernel/bpf/ringbuf.c at master (__bpf_ringbuf_reserve returns NULL when there is no space) -- read 2026-12-21. The map type was observed in the running kernel's BTF; nothing was loaded.

A BPF program cannot block. When the buffer is full, the event is gone. The only question is whether
anything records that it went.

```c
__u64 dropped;                                   /* .bss: read by the loader */

struct event *e = bpf_ringbuf_reserve(&events, sizeof(*e), 0);
if (!e) {
        __sync_fetch_and_add(&dropped, 1);
        return 0;
}
/* fill *e */
bpf_ringbuf_submit(e, 0);
```

* **Use `BPF_MAP_TYPE_RINGBUF` (5.8 and later) instead of the perf buffer.** It is shared across
  CPUs and keeps events in order. A perf buffer is one buffer per CPU, which wastes memory and
  reorders events between CPUs.
* **Count every failed `bpf_ringbuf_reserve` and `bpf_ringbuf_output`**, and report the count with
  the data.
* **On a perf buffer, pass a `lost_cb` to `perf_buffer__new`.** The kernel reports lost samples
  only to that callback.
* **Size the buffer from the longest consumer stall you accept.** Multiply that stall by the peak
  event rate and the record size. The size is a power of two and a multiple of the page size.
* **Treat a nonzero drop count as an incomplete data set**, and never report a rate or a total
  from it as if it were whole.

Failure-mode check: **if the consumer stalls for one second, how many events are lost, and which
number says so?**

This is the bounded half of `[R:a-queue-without-a-bound-has-no-overload-behaviour]`: refusal, made
visible. The same refusal on a map update is `[R:a-full-map-refuses-the-update]`.

## A full BPF map refuses the update, so every update's result is counted [R:a-full-map-refuses-the-update]

> Partly held by compiler:bpf_checked.h where the controls pack is installed; whether a tested failure is counted or only dropped is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel kernel/bpf/hashtab.c at master, alloc_htab_elem (both paths return -E2BIG when full); Linux kernel documentation, BPF > BPF_MAP_TYPE_HASH, with PERCPU and LRU Variants, Usage -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

A hash map holds at most `max_entries` keys. After that, an update with a new key returns `-E2BIG`.
The BPF program carries on, so a map that filled at three in the morning looks like a quiet system.

```c
__u64 map_full;                      /* .bss: read by the loader */

long err = bpf_map_update_elem(&flows, &key, &val, BPF_NOEXIST);
if (err == -E2BIG)
        __sync_fetch_and_add(&map_full, 1);
```

* **Check the result of every `bpf_map_update_elem`**, and count each failure by its error.
* **Delete an entry when its key ends**: on socket close, process exit or flow timeout. A map
  without deletes fills at a rate set by traffic, not by design.
* **Size `max_entries` from the measured number of live keys, with headroom.** A preallocated hash
  map allocates every entry when it is created, so the size is memory you pay at start.
* **Use an LRU hash only where losing an old entry is acceptable.** It evicts by recency, and the
  entry it evicts can be one still in use.
* **Export the counter, and alert when it moves.**

Failure-mode check: **when this map is full, which counter moves, and who reads it?**

A counter nobody reads is `[R:signal-needs-a-consequence]`. The same refusal on an event channel is
`[R:a-dropped-event-is-counted]`.

## A kernel struct field is read through a CO-RE relocation, never at a compiled-in offset [R:a-kernel-field-is-read-through-core]

> Partly held by pack-detector:object-gate.sh + lint:raw_kernel_offset.cocci where the controls pack is installed; whether an offset computed before the read came from the build host's headers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel documentation, BPF > libbpf > libbpf Overview, BPF CO-RE (Compile Once - Run Everywhere); libbpf src/bpf_core_read.h (bpf_core_field_exists) at master -- read 2026-12-21. The task_struct facts were observed on the running kernel's BTF; the C was not compiled (no clang on the machine).

A plain dereference compiles to a fixed offset taken from the headers on the build host. CO-RE
records which field was meant, and libbpf rewrites the offset at load from the target kernel's BTF.
If the field is gone, the load fails instead of the read going wrong.

```text
$ python3 btf.py      # parses /sys/kernel/btf/vmlinux; kernel 6.6.114
task_struct.state    ABSENT
task_struct.__state  bit offset 192 (byte 24)
```

```c
/* the offset is fixed when this compiles */
long s = *(long *)((char *)task + 24);
/* CO-RE: relocated for the kernel it loads on */
unsigned int s = BPF_CORE_READ(task, __state);
```

* **Read kernel memory through `BPF_CORE_READ` or a type marked `preserve_access_index`.** A
  `vmlinux.h` from `bpftool btf dump` marks every type, so a field access through it is relocated.
* **Build with `-g -O2 --target=bpf`.** Without `-g` the object carries no BTF, and libbpf has
  nothing to relocate against.
* **Handle a renamed field with a `___flavour` type and `bpf_core_field_exists`.** Declare
  `struct task_struct___old { long state; }` with `preserve_access_index`, and read through it only
  when the new name is absent.
* **Include no kernel-version header such as `linux/sched.h`** in a CO-RE program. Its offsets are
  the build host's, and they win silently.
* **Check that each target kernel ships BTF.** It needs `CONFIG_DEBUG_INFO_BTF=y` and
  `/sys/kernel/btf/vmlinux`. For one that has neither, pass an external BTF file through
  `btf_custom_path`.

Failure-mode check: **if this field is renamed in the next kernel, does the load fail, or does the
program read whatever sits at the old offset?**

The user-space side of the same record is `[R:a-bpf-record-is-defined-once]`. Loading on each kernel
is `[R:a-bpf-program-loads-on-every-kernel-it-ships-to]`.

## A kfunc or BPF feature is probed on the kernel it runs on, not assumed from the build host [R:a-kfunc-is-probed-on-the-running-kernel]

> Partly held by pack-detector:object-gate.sh + pack-test:load-matrix.sh where the controls pack is installed; whether a program that loads without the feature says so is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel documentation, BPF > BPF Kernel Functions (kfuncs), 1. Introduction and 3. kfunc lifecycle expectations; libbpf src/bpf_helpers.h (bpf_ksym_exists, __ksym) at master -- read 2026-12-21. The helper and kfunc counts were observed on the running kernel's BTF; the C was not compiled.

A header on the build host says what that host's kernel offered, and says nothing about the target.
Helpers are a stable interface, but the list stopped growing. Kfuncs are not stable. The
kernel documentation says they "can change from one kernel release to another".

```text
running kernel helpers: max id 211 | build-host header helpers: max id 211
kfunc bpf_rcu_read_lock    present in BTF       # kernel 6.6.114
```

```c
extern void bpf_rcu_read_lock(void) __ksym __weak;
extern void bpf_rcu_read_unlock(void) __ksym __weak;

if (bpf_ksym_exists(bpf_rcu_read_lock)) {   /* resolved at load, pruned if absent */
        bpf_rcu_read_lock();
        /* the path that needs it */
        bpf_rcu_read_unlock();
}
```

* **Declare every kfunc `__ksym __weak`, and call it only under `bpf_ksym_exists`.** A kfunc that is
  not weak and is missing fails the load of the whole object. libbpf's macro refuses at compile
  time a symbol that is not weak.
* **Gate helpers and map types inside the program with `bpf_core_enum_value_exists`.** The verifier
  removes the branch the running kernel cannot take.
* **Probe in the loader at start, with `libbpf_probe_bpf_helper`, `libbpf_probe_bpf_map_type` and
  `libbpf_probe_bpf_prog_type`.** Then choose a path, or refuse with the missing feature named.
* **Pin the kernel range a kfunc was tested on**, and treat a kernel outside it as untested. Its
  signature can change without a deprecation you will see.

Failure-mode check: **on the oldest and the newest kernel this ships to, which call fails the load,
and does the loader name it?**

That the load is tried on those kernels is `[R:a-bpf-program-loads-on-every-kernel-it-ships-to]`.

## A kprobe attaches to a symbol the compiler chose, so prefer a tracepoint or fentry, and check the target [R:a-kprobe-names-a-symbol-the-compiler-chose]

> Partly held by pack-detector:object-gate.sh --maps where the controls pack is installed; whether some calls to the function were inlined and are missed is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel documentation, Trace > Kernel Probes (Kprobes) and BPF > BPF Type Format (BTF); /proc/kallsyms and /sys/kernel/btf/vmlinux of the running kernel -- read and counted 2026-12-21. On kernel 6.1 in a virtual machine a kprobe on a bare name with only an .isra.0 form failed with No such file or directory, and one on the suffixed name attached, 2026-12-23.

A kprobe names a symbol, and the compiler decides the symbols. It can rename a function with a
`.isra.0` or `.constprop.0` suffix, inline it into some callers, or drop it. A tracepoint is placed
by a kernel developer, and an fentry program needs the function's BTF.

```text
$ python3 btf.py                    # kallsyms and BTF; kernel 6.6.114, nothing attached
vmlinux text symbols: 64002 compiler-suffixed (.isra/.constprop/.part/.cold): 1565
suffixed bases with NO bare-name symbol (kprobe by bare name fails): 1333
examples: ['rapl_event_update.isra.0', 'perf_iommu_stop.part.0', ...]
```

* **Use a tracepoint, or `tp_btf`, where one covers the event.** Kernel developers change
  tracepoints rarely and on purpose. That is a habit, not a promise of ABI.
* **Use fentry and fexit next.** They need a BTF `FUNC` entry for the target. On this kernel,
  2,123 plain text symbols had none.
* **Treat a kprobe as tied to one kernel build.** A suffixed name differs between compilers and
  configurations. Record it as a per-kernel value, never a constant.
* **Check the target at start**: find it in `available_filter_functions` or `/proc/kallsyms`, and
  fail with its name. A missing target found at start is cheaper than one found in production.
* **Test that the probe fires for each call path you rely on.** A function inlined into some
  callers attaches cleanly and never fires for those calls.

Failure-mode check: **if the compiler inlines this function into one more caller, which events stop
arriving, and what would tell you?**

Its cost on a hot path is `[R:a-probe-runs-on-the-core-it-traces]`.

## Fetch the next key before you delete this one, and expect a walk to repeat [R:a-map-walk-is-not-a-snapshot]

> Partly held by lint:walk_after_delete.cocci + lint:map_walk.yml map-iterator-delete + lint:map_walk.yml map-iterator-err where the controls pack is installed; whether a walk in Rust or Python deletes before it steps, and whether a key is counted twice is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits cilium/ebpf ece30d6; cilium cef0b371c8; calico d584d4df3; bpftrace bfd1c075, diffs read; cilium b5312923d9 and datadog-agent 18a2518408, messages read -- read 2026-12-23.

`bpf_map_get_next_key` finds your key and gives the one after it. If your key has gone, a hash map starts again
from the beginning, and an LPM trie goes on from somewhere else.

```c
int err = bpf_map_get_next_key(fd, NULL, &key);
while (!err) {
        __u32 cur = key;
        err = bpf_map_get_next_key(fd, &cur, &key);   /* first the next one */
        bpf_map_delete_elem(fd, &cur);                /* then the delete */
}
```

```text
keys returned from a map of 1000     5.10     6.1    6.6    6.12     7.0
hash, delete then next              48142   47681      -       -   46900
hash, next then delete               1000    1000      -       -    1000
LPM trie, delete then next            500       -    500     500    1000     500 entries left, except on 7.0
LPM trie, next then delete           1000       -   1000    1000    1000
```

Beside a program that added and deleted keys, one walk of the same map on 6.1 returned 6411 keys.

* **Take the next key first, then delete**, or collect the keys and delete them after the walk.
* **Put a limit on the number of steps.** Beside a busy writer the walk may not end soon by itself.
* **Count a key once.** Put the results in a map of your own by key, or a sum counts some of them twice.
* **A key that has gone before the lookup is not an error.** Go on with the next key.
* **Test the error at the end of the walk.** In cilium/ebpf, `Next` returns false both at the end and after
  `ErrIterationAborted`. Read `Err()`.
* **Read in batches when the map is large.** `bpf_map_lookup_batch` takes whole buckets. This was not run.
* **For a consistent picture, change maps.** Let the program write to one of two inner maps, and read the other.

Failure-mode check: **if entries come and go during this walk, which ones are counted twice, and which are
left?**

The order of a hash map in other languages is `[R:a-hash-map-has-no-order]`.

## Pull the headers into the linear part before you read a packet directly [R:a-packet-header-may-not-be-in-the-linear-part]

> Partly held by pack-test:linear_part.c + lint:short_packet.cocci + lint:stale_header.cocci where the controls pack is installed; whether a helper of the project moves the packet, or an XDP program meets headers in a fragment is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits cilium 53e0819091, 2876483d2d; calico aa3ea6436; katran 60e1b473; ovs e289f5e03, 10173ceaa, diffs read; cilium 2960b5f56a, afaa82e9f1, calico fc5879697 and ovs f1112037d, messages read -- read 2026-12-23.

`data` to `data_end` is the linear part of the packet and not the packet. The rest is in fragments. How much is
linear depends on the sender, the driver and the offload, so your test traffic may never show it.

```c
if (data + 54 > data_end) {                          /* not linear, and perhaps not short */
        if (skb->len < 54)
                return TCX_NEXT;                     /* really short: ARP, or a small UDP packet */
        if (bpf_skb_pull_data(skb, 54))
                return TCX_DROP;
        data = (void *)(long)skb->data;              /* every old pointer is dead */
        data_end = (void *)(long)skb->data_end;
        if (data + 54 > data_end)
                return TCX_DROP;
}
```

```text
at tcx egress, kernels 6.6 and 7.0   length   linear   after bpf_skb_pull_data(skb, 54)
UDP send                                600      600      600
AF_PACKET send through a TX ring        600       14       54
TCP send of 1000 bytes                 1066       66       66        headers only, no payload
```

* **Compare with `skb->len` to learn whether the packet is short.** Compare with `data_end` only to learn
  whether you may read directly.
* **Short is not broken.** 54 bytes are Ethernet, IPv4 and TCP. An ARP request has 42, and so has an empty UDP
  packet. A program that drops all below 54 cuts off the network. Read the protocol first, then its header.
* **Pull what you will read, once, near the start.** For a few bytes `bpf_skb_load_bytes` does it with no pull.
* **Make every pointer again after a pull**, or after any helper that changes the packet. The verifier insists
  on it in BPF. In a kernel module `pskb_may_pull` does the same thing, and nobody insists: Open vSwitch had
  kept old header pointers in two places.
* **Pull the whole length when a UDP packet may come from GRO.** Calico saw a partial pull crash a kernel.
* **XDP has no `skb`.** With multi-buffer XDP the rest is behind `bpf_xdp_load_bytes`. This was not run.
* **Test with a sender that leaves only the Ethernet header linear**: `AF_PACKET` with a TX ring does so.

Failure-mode check: **when this test fails, is the packet short, or are its bytes only somewhere else?**

What the verifier wants from the test itself is `[R:a-bounds-check-is-on-the-register-it-guards]`.

## A per-CPU map keeps other CPUs out, and does not keep out another program on the same CPU [R:a-per-cpu-buffer-has-one-user-at-a-time]

> Partly held by pack-detector:load-matrix.sh where the controls pack is installed; whether two programs that share a per-CPU map can interrupt each other is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits falcosecurity/libs 4bbd7852, a3b62311, c8036ab2; tetragon 75469da95, 3653256d4; tracee 35bd8c1b; opentelemetry-ebpf-profiler 83655bb; kernel/trace/bpf_trace.c in the 7.0 source -- read 2026-12-23. Reproduced the same day in virtual machines on kernels 6.1, 6.6, 6.12 and 7.0.0-56 with clang 21.1.8.

A program too big for its 512-byte stack builds its event in a per-CPU map. That is safe from the other
CPUs. A task switch or an interrupt can still start another program on this CPU, and it gets the same slot.

```c
struct buf *b = bpf_map_lookup_elem(&scratch, &zero);   /* PERCPU_ARRAY, shared by two programs */
b->tid = tid;
/* ... a long build; another program may run here ... */
if (b->tid != tid)                                      /* it did: the record is now a mixture */
        __sync_fetch_and_add(&torn, 1);
```

```text
two fentry programs, four threads on one CPU, a build made long on purpose, kernel 7.0.0-56:
default (lazy) preemption   10005 runs     41 records overwritten   1265 per-CPU increments lost
preempt=full                 6682 runs    455 records overwritten   3272 per-CPU increments lost
the same with one program: 0 overwritten, but 100405 runs skipped by the kernel's recursion guard
```

* **Give each program its own scratch map**, unless its hooks run with preemption off and no interrupt
  uses the buffer. fentry, fexit, tp_btf and LSM
  programs stop only migration to another CPU. In the same test two
  kprobes and two syscall raw tracepoints did not collide.
* **Claim the buffer, and test the claim before you send.** Write an owner id first. If it changed, drop the
  record and count it (`[R:a-dropped-event-is-counted]`). Falco does this.
* **Take a free slot from a small pool, or key a hash map by thread, CPU and interrupt level**, when a
  dropped event is not acceptable. The thread id alone is not enough: every idle task has pid 0.
* **Claim with one atomic instruction.** A read followed by a write lets two programs take one slot. An atomic
  that returns the old value needs kernel 5.12; 5.10 refused to load it.
* **Use `__sync_fetch_and_add` on a per-CPU counter too**, if two programs or an interrupt add to it.
* **Read `recursion_misses` in `bpftool prog show`.** The kernel does not start a tracing program that is
  already running on this CPU. That event is lost, and no counter of yours sees it.

Failure-mode check: **if this program stops half way and another one runs on this CPU, which bytes of its
record are still its own?**

A counter shared between CPUs is `[R:a-shared-bpf-counter-is-per-cpu-or-atomic]`.

## A tracing program runs on the core where its event fires, so an isolated core pays for it [R:a-probe-runs-on-the-core-it-traces]

> Written down from Linux kernel include/linux/filter.h at master (__bpf_prog_run: two sched_clock() reads per run while bpf_stats_enabled is set); kernel/bpf/ringbuf.c at master (bpf_ringbuf_commit queues irq_work unless BPF_RB_NO_WAKEUP); Linux kernel documentation, Trace > Kernel Probes (Kprobes) -- read 2026-12-21. The sysctl was read on this machine; nothing was attached or measured.

A tracing program is not a separate observer. It runs on the CPU where the event fired, inside the
thread that fired it, before that thread continues. A probe on a syscall that a latency-critical thread
makes runs on that thread's isolated core.

```sh
# not run here: needs root. Measure only for a window; stats cost two clock reads a run
sysctl -w kernel.bpf_stats_enabled=1
bpftool prog show id 42          # run_time_ns and run_cnt: the mean cost per event
sysctl -w kernel.bpf_stats_enabled=0
```

* **List the cores each program can run on**, from the events it attaches to. A probe on a
  syscall or a scheduler event runs on every core that makes it.
* **Filter first.** Test the CPU or the process against a `const volatile` value at the top of the
  program, before any map lookup, so an untraced core pays a compare and a return.
* **Submit from an isolated core with `BPF_RB_NO_WAKEUP`**, and poll the ring buffer from a
  housekeeping core. The default wakeup raises irq_work on the core that submitted.
* **Measure the cost on the production kernel, under load, with stats on for the window only.**
  The measurement adds its own cost.
* **Prefer fentry to kprobe on a hot function.** A kprobe that cannot use ftrace traps through a
  breakpoint on every hit.

Failure-mode check: **which core runs this program when its event fires, and is that a core whose
latency you are paid to protect?**

The requirement lives at the system layer: `[R:answer-the-requirement-at-its-layer]`. The
measurement matches the regime: `[R:a-measurement-matches-the-regime-it-reports]`. A syscall on the
path is already `[R:no-syscall-on-a-bounded-path]`. A probe makes it cost more.

## A counter that every CPU writes is per-CPU, or updated atomically [R:a-shared-bpf-counter-is-per-cpu-or-atomic]

> Partly held by lint:shared_plain_add.cocci where the controls pack is installed; whether a counter reached through a helper or a pointer is atomic is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Linux kernel documentation, BPF > BPF_MAP_TYPE_ARRAY and BPF_MAP_TYPE_PERCPU_ARRAY, Usage > Concurrency and Examples > Userspace -- read 2026-12-21. The CPU masks were read on this machine; nothing was loaded; run in virtual machines on kernels 6.1 and 7.0, 2026-12-23: four threads made 4,000,000 plain increments and the count read 3,024,610 on 7.0; the atomic and the per-CPU form were exact.

The same program runs on every CPU at once. A shared map value is one memory location, and `*n +=
1` is a load and a store, so two CPUs that interleave lose an increment.

```c
__u64 *n = bpf_map_lookup_elem(&counts, &key);  /* ARRAY: one slot for all CPUs */
if (n)
        *n += 1;                                /* loses increments under load */
if (n)
        __sync_fetch_and_add(n, 1);             /* exact, but one contended line */
/* PERCPU_ARRAY: one slot per CPU, summed in user space */
```

* **Count hot events in a per-CPU map.** Each CPU writes its own slot, so no other CPU can
  lose an update of yours, and no line bounces between cores. Another program on the same CPU still can:
  `[R:a-per-cpu-buffer-has-one-user-at-a-time]`.
* **Use `__sync_fetch_and_add` for a shared value** that must stay a single number. Every CPU
  then contends for that one cache line.
* **Read a per-CPU value with a buffer for every possible CPU, not every online one.** Size it
  with `libbpf_num_possible_cpus()`. Each element is aligned to 8 bytes.
* **Look up with `bpf_map__lookup_elem`, which takes the size of your buffer.** With a buffer for the online
  CPUs only, it returned -22. `bpf_map_lookup_elem` has no size to check and writes past the end.
* **Test on a host where `possible` and `online` differ**, such as a VM with hotplug slots. Where
  they match, a buffer sized by online CPUs passes the test.
* **Sum the slots in user space, and read the sum as approximate.** The slots are not read at one
  instant.

Failure-mode check: **how many CPUs can run this program at the same moment, and what happens to an
increment when two of them do?**

The cost of the atomic choice is `[R:no-false-sharing-on-a-hot-line]`.

## A program's read-only configuration is set before load, because load freezes it [R:a-skeleton-is-configured-before-load]

> Partly held by lint:skeleton_late_write.cocci where the controls pack is installed; whether a loader outside C, or one that loads in another function, writes too late is held by this instruction alone, and without the pack so is the whole rule.

> Written down from libbpf src/libbpf.c at master: bpf_object__populate_internal_map ('Freeze .rodata and .kconfig map as read-only from syscall side') and the re-mmap() with PROT_READ for a BPF_F_RDONLY_PROG map after load; aya-rs/aya at main, aya/src/bpf.rs (EbpfLoader::set_global: with must_exist true, load fails with ParseError::SymbolNotFound) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

A `const volatile` global sits in `.rodata`. The loader can write it between open and load. At load
the verifier reads it as a constant and prunes the code it rules out. Then libbpf freezes the map, so
the value is fixed for the program's life.

```c
/* probe.bpf.c */
const volatile bool filter_tgid = false;
const volatile __u32 target_tgid;

/* loader.c */
struct probe_bpf *skel = probe_bpf__open();
skel->rodata->filter_tgid = true;        /* before load: the verifier sees it */
skel->rodata->target_tgid = tgid;
probe_bpf__load(skel);
/* after load, a write to skel->rodata faults: the page is PROT_READ */
```

* **Write every `rodata` value between open and load**, in one function, so the order is visible.
* **Use `const volatile` for what is fixed for the program's life.** The verifier then removes the
  dead branches, and the program on the hot path is shorter.
* **Put configuration that changes at run time in `.bss`, `.data` or a map**, and read it in the
  program on every run.
* **With aya, call `EbpfLoader::set_global` with `must_exist` true.** A misspelled name then fails
  the load and is not set on nothing.

Failure-mode check: **is every write to this program's read-only data before the load call, and
does a misspelled name fail the load?**

## A system-call number means nothing until you know the ABI of the call [R:a-syscall-number-needs-its-abi]

> Partly held by type:bpf_syscall.h, syscall_twins.c + pack-detector:syscall-abi.sh + pack-detector:syscall-abi.sh seccomp where the controls pack is installed; whether each filter has an entry in the 32-bit table too is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tracee 99a2acab, 41658fb6; falcosecurity/libs a13ad07a, b9051b59; tetragon a5aa77af1, 7a6715b08, diffs read; tracee 29f5ee9d and moby 5a345809bc, messages read -- read 2026-12-23.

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

## A verifier rejection is fixed from the register state at the failing instruction [R:a-verifier-rejection-is-read-at-its-instruction]

> Written down from Linux kernel documentation, BPF > eBPF verifier; libbpf src/libbpf.h (bpf_object_open_opts.kernel_log_level, bpf_program__set_log_level) at master -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

The last line of a verifier log names the symptom, such as `R2 invalid mem access 'scalar'`. The
cause is earlier, at the instruction where that register lost its type or its bounds. A fix made
without finding that instruction holds only while the compiler keeps the same code.

```c
LIBBPF_OPTS(bpf_object_open_opts, opts,
        .kernel_log_level = 2,      /* full log: register state at each instruction */
);
struct probe_bpf *skel = probe_bpf__open_opts(&opts);
```

* **Read the log backwards from the failing instruction** to where the register last changed
  type: a pointer turned into a scalar, or a bound that was lost.
* **Map the instruction to the source** with `llvm-objdump -d -l` on the object, so you know which
  source line the compiler turned into it.
* **Name the fix by the register state it changes.** Write the reason in a comment, such as "keeps
  the bound on r2", not "reordered until it loaded".
* **Record the processed-instruction count with `veristat`** for each program, so a change that
  moves it towards the limit shows up in review.

Failure-mode check: **which register, at which instruction, did this change fix, and would the next
clang release keep it fixed?**

The commonest cause found this way is `[R:a-bounds-check-is-on-the-register-it-guards]`.

<!-- relearn:generated v0.8.1 sha256=ed3951a8886c34e646f8c749777b1ee0755ed560ddf90d2f6141f3cb07117cf9 rules=R:a-bounds-check-is-on-the-register-it-guards,R:a-bpf-loader-holds-cap-bpf-not-root,R:a-bpf-program-lives-as-long-as-its-last-reference,R:a-bpf-program-loads-on-every-kernel-it-ships-to,R:a-bpf-record-is-defined-once,R:a-bpf-timestamp-names-its-clock,R:a-dropped-event-is-counted,R:a-full-map-refuses-the-update,R:a-kernel-field-is-read-through-core,R:a-kfunc-is-probed-on-the-running-kernel,R:a-kprobe-names-a-symbol-the-compiler-chose,R:a-map-walk-is-not-a-snapshot,R:a-packet-header-may-not-be-in-the-linear-part,R:a-per-cpu-buffer-has-one-user-at-a-time,R:a-probe-runs-on-the-core-it-traces,R:a-shared-bpf-counter-is-per-cpu-or-atomic,R:a-skeleton-is-configured-before-load,R:a-syscall-number-needs-its-abi,R:a-verifier-rejection-is-read-at-its-instruction -- DO NOT EDIT; regenerate with `relearn build` -->
