+++
tag = "R:a-reference-promises-more-than-a-pointer"
title = "Make a reference only when all its promises hold; until then stay with raw pointers"
error_class = "Turning a raw pointer into `&T` or `&mut T` for convenience when it may be misaligned, uninitialised, aliased or changed by someone else, which is undefined behaviour even if nothing reads through it"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
source = "Commits git2-rs 24344d7, 09269c6; libbpf-rs ac0ead9, c570d58; nix c98b13e -- read 2026-12-23, for what was added that day; the trybuild case run with rustc 1.100.1; gtk-rs-core 5002ac63, b5a4071e, read the same day, and the write through a shared reference run with Miri"
status = { kind = "partial", by = "compiler:rustc::invalid_reference_casting + lint:clippy::mut_from_ref + pack-test:Miri", uncovered = "an invented lifetime, and aliasing that no Miri test reaches", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96, a test that wrote through two `&mut` to one byte passed in a normal run, and Miri reported undefined behaviour in it."
+++

A `&T` promises that the address is aligned and not null, that a valid `T` is there, and that nobody
changes it while the reference lives. A `&mut T` promises that nobody else even looks. The optimiser
relies on all of this, whether or not you read anything.

* **Use `&raw const` and `&raw mut`** for the address of a field, so that no reference exists on the
  way: `&raw mut (*header).length`.
* **A pointer made from a reference reaches only what the reference covers.** From `&header` you may
  not step to the data behind the header, though the address is right. Keep the pointer to the whole
  buffer and derive both from it. The program prints the right value either way, and Miri reports the
  undefined behaviour. quinn fixed three of these in its control-message code (9e1c1e57,
  b4653802, b83e917b).
* **Give C a pointer from `&raw mut` when C writes through it.** `&out as *const u32 as *mut u32` compiles,
  and the optimiser may still treat `out` as constant. Debug and release builds printed the right number, and
  Miri reported a write through a shared reference. gtk-rs had this twice (5002ac63, b5a4071e).
  `clippy::ptr_cast_constness` marks the cast.
* **Read a packed or received structure with `read_unaligned`**, by value
  (`[R:a-byte-buffer-has-the-alignment-of-a-byte]`). A reference to a packed
  field does not compile (E0793).
* **Never have two `&mut` to one place**, not even briefly or on one thread. Get several from a slice
  with `split_at_mut`.
* **Memory that others change is never behind a plain reference**: shared memory, a buffer the kernel
  is still filling, a device register. Use atomics or raw pointers.
* **A reference to a `static mut` is refused by edition 2024.** Use an atomic, a `Mutex` or a
  `OnceLock`.
* **A slice needs a valid pointer even when it is empty.** `slice::from_raw_parts(null(), 0)` is
  undefined behaviour, and C often passes exactly that, so test for null first.
* **A lifetime made from a raw pointer is invented.** Tie it to something real in the signature, or the
  compiler accepts any. `fn name<'a>(&self) -> &'a CStr` hands out a `'static` string from a value about to be
  dropped. Three binding crates had shipped this; the repair is `&self -> &CStr`.
* **Tie it to the value that can free the memory, not to a longer one.** In libbpf-rs the name was tied to the
  object. Another method on the map could free it first (c570d58).
* **Hold that with a test that must not compile.** Write the wrong use in a file for `trybuild`, and expect
  `E0597`. No lint reports an invented lifetime.

Failure-mode check, for each `&*pointer`: **who else can write here while this reference lives?**
