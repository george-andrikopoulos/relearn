+++
tag = "R:memory-is-written-before-it-is-read"
title = "Reserved memory is not a value until it has been written, so hold it as MaybeUninit"
error_class = "Making a buffer with `Vec::with_capacity` and `set_len`, or a value with `mem::zeroed`, and then reading it or making a reference to it before every byte is written, which works in tests and is undefined behaviour"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:memory-is-written-before-it-is-read] + lint:clippy::uninit_vec + pack-test:Miri", uncovered = "padding, and the one place where `set_len` is allowed", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96, a function that returned such a buffer passed in a normal run; Miri reported a read of uninitialised memory, and clippy reported the `set_len`."
+++

```rust
let mut buffer: Vec<u8> = Vec::with_capacity(size);
// SAFETY: `read_into` writes at most `size` bytes to this address and returns how many.
let written = unsafe { read_into(buffer.as_mut_ptr(), size) };
assert!(written <= size);
// SAFETY: the first `written` bytes were initialised by the call above.
unsafe { buffer.set_len(written) };
```

* **`set_len` comes after the write**, with the number of bytes that were really written.
* **Start with `vec![0; n]`.** Zeroing is usually too cheap to notice, and nothing needs to be proved.
  Go on only with a measurement.
* **Use `MaybeUninit<T>`** for one value, or `[MaybeUninit<T>; N]` for an array, and `assume_init` once
  everything is written. `mem::uninitialized` is never right.
* **`mem::zeroed` is valid only where all zeros are a value.** References, `NonNull`, `Box` and function
  pointers have none. For a plain Windows structure it is the usual way.
* **Padding is uninitialised too.** Viewing a struct as bytes to write or to hash reads it. `zerocopy` and
  `bytemuck` refuse such types at compile time.
* **It can also leak.** Sending a buffer that was never filled sends old memory.
* **If a panic can happen half way**, the elements written so far are not dropped, or are dropped twice,
  unless a guard counts them.

Failure-mode check, for each `set_len` and `assume_init`: **which line wrote the last byte, and what if it
wrote fewer?**
