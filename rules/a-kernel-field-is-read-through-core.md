+++
tag = "R:a-kernel-field-is-read-through-core"
title = "A kernel struct field is read through a CO-RE relocation, never at a compiled-in offset"
error_class = "Reading a kernel struct field at the offset the build host's headers gave, so that on another kernel the program loads and reads whatever field now sits at that offset"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel documentation, BPF > libbpf > libbpf Overview, BPF CO-RE (Compile Once - Run Everywhere); libbpf src/bpf_core_read.h (bpf_core_field_exists) at master -- read 2026-12-21. The task_struct facts were observed on the running kernel's BTF; the C was not compiled (no clang on the machine)"
status = { kind = "partial", by = "pack-detector:object-gate.sh + lint:raw_kernel_offset.cocci", uncovered = "whether an offset computed before the read came from the build host's headers", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. A read-only parse of /sys/kernel/btf/vmlinux on WSL2 kernel 6.6.114 (Python 3.12.3, no bpf() call) found no `task_struct.state` and a `task_struct.__state` at byte 24: the field was renamed in 5.14, so a program built against older headers names a field this kernel does not have."
+++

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
