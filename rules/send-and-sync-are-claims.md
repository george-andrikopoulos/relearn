+++
tag = "R:send-and-sync-are-claims"
title = "Implement Send or Sync by hand only with the reason written down, because the compiler had refused for one"
error_class = "Adding `unsafe impl Send` or `Sync` to make an error go away, when the type holds a raw pointer or a handle that belongs to one thread, so that a data race is now possible from safe code"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:held_ffi::never_send + pack-detector:ast-grep[send-without-a-bound] + lint:clippy::non_send_fields_in_send_ty", uncovered = "a raw pointer in a type that no such line covers, a type without parameters, and a bound that is too weak", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96 a struct holding a `*mut u8` was refused as not `Send`, which is the compiler saying that it cannot tell."
+++

Raw pointers are neither `Send` nor `Sync`, so that whoever builds on one has to decide. The error is a
question: may another thread use this, and drop it?

```rust
// SAFETY: the pointer is the only one to its allocation, as in `Box<T>`, so moving
// the owner to another thread moves the data with it.
unsafe impl<T: Send> Send for Buffer<T> {}
```

* **`Send`: another thread may own it and drop it.** False for a window, a COM object in an apartment, and
  a lock guard that must be released where it was taken.
* **`Sync`: two threads may use `&T` at once.** False as soon as a `&self` method changes something without
  a lock or an atomic.
* **Carry the bound over**: `T: Send` for `Send`, and usually `T: Sync` for `Sync`. Without it, your type
  smuggles an `Rc` across.
* **Decide the two separately.** Many foreign handles may move and may not be shared.
* **State "never" as well.** A `PhantomData` of `*const ()` as a field makes a type stay on its thread, whatever
  its other fields are.
* **Pin the decision with a test**: `const fn send<T: Send>() {} const _: () = send::<Buffer<u8>>();`.
* **Ask the library's documentation** which threads may call it. "Thread-safe" and "may be used from any
  one thread" are different promises.

Failure-mode check, for each such `impl`: **two threads hold this at the same moment and both call every
method: what goes wrong?**
