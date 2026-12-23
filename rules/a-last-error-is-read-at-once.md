+++
tag = "R:a-last-error-is-read-at-once"
title = "Read the operating system's last error on the line after the call that failed"
error_class = "Reading `GetLastError` or `errno` after another call -- a log line, an allocation, a destructor -- which may have replaced it, or reading it when the function did not fail or reports errors in another way"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-detector:ast-grep[last-error-by-hand] + type:held_ffi::os_call", uncovered = "which return value means failure for the function called", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. On Windows 11 the error of a failed `CreateFileW` was 3, and 0 after one more call that succeeded."
+++

```rust
// SAFETY: `handle` is open and owned by us.
if unsafe { FlushFileBuffers(handle) } == 0 {
    return Err(io::Error::last_os_error());   // nothing between the call and this
}
```

The last error is one number for each thread, and any call may write to it, successful or not.
Formatting a message, dropping a `File` and allocating memory are calls.

* **Take it first, and do everything else afterwards.** `let error = io::Error::last_os_error();` comes
  before the log line that uses it.
* **Read it only after a failure.** After a success it is an old value or nothing.
* **Know how this function reports.** Some return the code itself (the registry functions and most
  `pthread_*` calls), COM returns an `HRESULT`, and Winsock has `WSAGetLastError`. For those the last
  error says nothing.
* **Where 0 is also a proper result**, as in `SetWindowLongPtrW`, set the last error to 0 before the
  call, and read it when 0 comes back.
* **On Unix, `EINTR` means "try again"** for most calls that wait. The standard library does that for
  its own calls and not for yours.
* **Name the call in the error**, with the number (`[R:errors-name-what-failed]`): "access denied" alone
  does not say to what.

Failure-mode check, for each `last_os_error`: **what runs between the failing call and this line,
destructors included?**
