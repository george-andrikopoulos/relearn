+++
tag = "R:a-panic-stops-at-a-foreign-caller"
title = "A callback given to foreign code catches its own panics, because one that escapes ends the process"
error_class = "Passing a Rust function to C or Windows as a callback, or exporting one, and letting it panic, so that a failed `unwrap` ends the host program without any clean-up"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:held_ffi::call::guard + pack-detector:ast-grep[extern-fn-without-a-catch]", uncovered = "code in a callback before its guard, and a callback made by a macro", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96 on Windows, a panic in an `extern \"C\"` function ended the process, although the caller had wrapped the call in `catch_unwind`."
+++

```rust
extern "system" fn on_event(context: *mut c_void, code: u32) -> u32 {
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `context` is the `&Handler` registered below, which outlives the registration.
        let handler = unsafe { &*context.cast::<Handler>() };
        handler.event(code)
    }));
    outcome.unwrap_or(ERROR_UNHANDLED_EXCEPTION)
}
```

A panic cannot travel through frames that Rust did not build. Since Rust 1.81 it aborts at the edge of
an `extern "C"` function. Before that, it was undefined behaviour.

* **Catch it in the outermost function**, and return the error value that the other side understands.
* **Put no logic there.** Convert the arguments, call a safe function that returns `Result`, and convert
  the answer. Then there is little that can panic.
* **Record the panic**, since the caller learns only a number.
* **`extern "C-unwind"`** exists for the case where both sides agree to let it pass.
* **With `panic = "abort"` nothing is caught.** The process ends at the first panic, so the rule is then
  not to panic at all.
* **The context pointer must outlive the last callback.** Unregister, wait until none is running, and
  only then free it.
* **A callback may arrive on another thread**, so what it reaches must be `Sync`.

For Python the same edge is `[R:a-panic-never-crosses-into-python]`.

Failure-mode check, for each `extern` function: **which line in it can panic, and what does the caller
receive then?**
