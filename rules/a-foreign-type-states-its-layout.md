+++
tag = "R:a-foreign-type-states-its-layout"
title = "A type shared with foreign code states its layout, and accepts every value the other side can send"
error_class = "Passing a Rust struct with the default layout to C, or receiving a C integer as a Rust `bool` or `enum`, when Rust may reorder the fields and a value outside the listed ones is undefined behaviour at the moment it arrives"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "compiler:rustc::improper_ctypes + compiler:const-assertion[size_of,offset_of] + pack-detector:ast-grep[bool-from-c]", uncovered = "a Rust enum that receives a number it does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96, a struct of a `u8`, a `u32` and a `u8` took 12 bytes with `repr(C)` and 8 without, and Miri reported undefined behaviour for a `bool` made from the byte 3."
+++

```rust
#[repr(C)]
pub struct RawReply { kind: u32, length: u32 }          // plain numbers: any bits are valid

impl Reply { fn from_raw(raw: RawReply) -> Result<Self, UnknownKind> { Kind::known(raw.kind).map(Self) } }
```

* **`#[repr(C)]` on every struct that crosses**, and `#[repr(transparent)]` on a newtype around one
  field.
* **Receive numbers and make enums afterwards.** A Rust `enum` or `bool` with a value it does not list is
  undefined behaviour before any `match` runs. This is `[R:parse-dont-validate]` at the last edge there
  is.
* **Check the size at compile time**: `const _: () = assert!(size_of::<RawReply>() == 8);`, against the
  number from the C side.
* **Use `c_int`, `c_long` and `c_char`** where the header does. `c_long` has 32 bits on 64-bit Windows and
  64 on Linux, and `c_char` is signed on some machines and not on others.
* **Generate the declarations** with `bindgen`, or take them from `windows-sys` or `libc`. A wrong
  hand-written signature links without complaint.
* **Fill in the size field.** Many Windows structures begin with `cbSize`, and the call fails without it.
* **`Option<extern "C" fn()>` is the nullable function pointer.** A plain one may never be null.

Failure-mode check, for each field that arrives from outside: **which bit pattern would be invalid here,
and who rules it out?**
