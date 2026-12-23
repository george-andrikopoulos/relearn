+++
tag = "R:a-byte-buffer-has-the-alignment-of-a-byte"
title = "Read a structure out of bytes with read_unaligned or a checked cast"
error_class = "Casting a pointer into a Vec<u8> or a byte slice to a structure or a wider integer and dereferencing it, although such an address need not be aligned, so it works by luck until the allocator, the length or the architecture changes"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits nix f4fc06d, 0a99945; rustix af0af27; arrow-rs 3a2c3568; winit 2b1c8cea; aya 5f0ff169; qdrant 95ce71103, diffs read; nix 15ed5a5 and memchr 4ee2398, messages read -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::cast_ptr_alignment + type:zerocopy::FromBytes + pack-test:Miri[-Zmiri-symbolic-alignment-check]", uncovered = "a cast through c_void or a type parameter that no Miri test runs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Six projects had read a wider type at an address that need not be aligned for it. The example ran with rustc 1.100.1 and Miri."
+++

A `[u8]` promises alignment 1. The address is often a multiple of 8 by luck, since the allocator gave it, and
then all tests pass. winit crashed only on a Raspberry Pi.

```rust
#[repr(C)] #[derive(Clone, Copy)] struct Rec { len: u32, id: u32 }

let r = unsafe { &*b.as_ptr().cast::<Rec>() };                    // wrong
let r = unsafe { b.as_ptr().cast::<Rec>().read() };               // wrong too

assert!(b.len() >= size_of::<Rec>());
let r = unsafe { b.as_ptr().cast::<Rec>().read_unaligned() };     // right
```

```text
b begins at an odd address:   debug build                               release build    Miri
&*                            panics: misaligned pointer dereference    passes           Undefined Behavior
read()                        passes                                    passes           Undefined Behavior
read_unaligned()              passes                                    passes           passes
```

* **Copy the value out with `read_unaligned`**, after a test of the length.
* **Only for a type that every pattern of bytes fits.** A `bool`, an `enum` or a `char` in it is Undefined
  Behavior when the byte is wrong: Miri refused a `bool` read from a 2. Use `TryFromBytes` of `zerocopy`.
* **Let `zerocopy` or `bytemuck` do it** without `unsafe`. `Rec::read_from_bytes(b)` copies, and wants exactly
  the size of `Rec`. For a longer buffer take `read_from_prefix`.
  `Rec::ref_from_bytes(b)` borrows, and here it returned an error.
* **When the callee needs an aligned buffer, make one**: a `Vec<u64>`, or a wrapper with `#[repr(align(8))]`.
* **Turn on `clippy::cast_ptr_alignment`.** It is off by default, and it marked both wrong lines above.
* **Do not trust the debug check alone.** It saw the reference and not the `read()`. Run Miri.
* **Test at an odd address.** Put the bytes at offset 1 of an aligned array, so that luck cannot help.
* **For numbers use `u32::from_le_bytes`.** It needs no alignment, and it states the byte order.

Failure-mode check: **what in the type of this buffer says that its address is a multiple of 4?**

The other promises of a reference are `[R:a-reference-promises-more-than-a-pointer]`.
