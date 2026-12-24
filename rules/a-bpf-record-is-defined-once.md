+++
tag = "R:a-bpf-record-is-defined-once"
title = "A record that crosses between a BPF program and user space is defined once, for both sides"
error_class = "Declaring the event or map value struct separately in the BPF program and in the user-space loader, so that a field added on one side shifts the layout and user space reads the wrong bytes without an error"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "aya-rs/aya-template at main: the {{project-name}}-common crate (#![no_std], #[repr(C)], unsafe impl aya::Pod behind the user feature) shared by the -ebpf and user crates -- read 2026-12-21. Not built: the BPF target needs bpf-linker, absent on this machine; extended from commits bcc d3b8def9, c2d8f9b4; tetragon d86c94244, read 2026-12-23; the padding claims run in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23"
status = { kind = "partial", by = "pack-detector:record-layout.sh + compiler:bpf_record.h + lint:record_unset.cocci", uncovered = "whether a loader in Rust or Go, or a struct under another name, has the same layout", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. aya's own template splits a project into three crates: the BPF program, the user-space loader and a common crate holding the types both use. A ring buffer or map hands user space bytes, and nothing checks them against the type the reader casts them to."
+++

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
