+++
tag = "R:a-handle-closes-itself"
title = "A handle from the operating system is owned by a type that closes it once, and knows which value means failure"
error_class = "Keeping a raw handle or descriptor as a number and closing it by hand on each path, so that an early return leaks it or closes it twice, or testing it against null when this function reports failure with -1"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-handle-closes-itself] + type:OwnedFd + type:OwnedHandle + pack-detector:ast-grep[raw-handle-is-kept]", uncovered = "a raw number in a local variable, and the failure value to test for before a handle is wrapped", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. On Windows 11 a failed `CreateFileW` returned `INVALID_HANDLE_VALUE` and not null, a failed `OpenProcess` returned null and not that, and `GetCurrentProcess()` is equal to `INVALID_HANDLE_VALUE`."
+++

```rust
// SAFETY: `path` ends in a NUL and outlives the call. The other pointers may be null.
let raw = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ, 0, null(), OPEN_EXISTING, 0, null_mut()) };
if raw == INVALID_HANDLE_VALUE { return Err(io::Error::last_os_error()); }
// SAFETY: `raw` was just returned to us, is valid, and nobody else owns it.
let file = unsafe { OwnedHandle::from_raw_handle(raw) };
```

* **Wrap it on the next line**, in `OwnedHandle` on Windows or `OwnedFd` on Unix. Every `?` after that
  closes it.
* **Read what failure looks like, for each function.** `CreateFileW` returns -1, `OpenProcess` and
  `CreateEventW` return null. The wrong test passes a failure on as a handle.
* **-1 is also a valid pseudo-handle**: the current process. A failed open passed on without a check can
  therefore act on your own process.
* **Match the closing call**: `CloseHandle`, `FindClose`, `RegCloseKey`, `CloseServiceHandle` and
  `closesocket` are different. Make a type for each, with a `Drop` that calls its own.
* **Never close what you only borrowed.** `BorrowedHandle<'_>` in a signature says so. A handle closed
  twice may by then belong to someone else.
* **Neither `Copy` nor `Clone`** for an owner. Duplicate with `try_clone`.
* **Do not let children inherit it**, unless that is the purpose.

Failure-mode check, for each raw handle: **what closes this if the next line returns early, and what
does its failure value look like?**
