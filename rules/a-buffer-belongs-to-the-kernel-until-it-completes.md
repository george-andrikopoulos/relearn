+++
tag = "R:a-buffer-belongs-to-the-kernel-until-it-completes"
title = "Keep an I/O buffer alive until its completion arrives, not until you lose interest"
error_class = "Freeing or reusing the buffer of an io_uring operation when the future is dropped, the timeout fires or the ring is closed, while the kernel can still write to it"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits glommio 6466125; compio b5d3119; tokio-uring 4b0e07e; folly 47ba70b79, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "type:held_ffi::inflight::InFlight + lint:clippy::disallowed_methods[R:a-buffer-belongs-to-the-kernel-until-it-completes]", uncovered = "a registered buffer, an address or iovec that an operation points to, and a ring of another crate", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. glommio, compio, tokio-uring and folly had each let go too soon of memory that an operation still used. The example ran on kernel 6.6.114 with io_uring called directly from C."
+++

With `read`, the kernel has finished with the buffer when the call returns. With io_uring it finishes when the
completion arrives. Dropping a future or passing a timeout tells the kernel nothing.

```text
a read of a pipe is submitted, and then somebody writes to the pipe:
buffer freed, the same address given to a new owner     the new owner reads "written by the kernel"
ring closed, its memory still mapped                    buffer changed in 2000 of 2000 runs
ring closed and unmapped                                buffer changed in    0 of 2000 runs
cancelled, and both completions seen                    buffer unchanged
```

* **Give the buffer to the operation, and take it back from the completion.** So `read(buf).await` returns the
  buffer: `(result, buf)`. A safe function that takes a `&mut [u8]` cannot promise this.
* **`SEND_ZC` completes twice, and the buffer is yours after the second.** The first completion has `F_MORE`,
  the second `F_NOTIF`. A buffer filled again after the first changed 174080 of the 178176 bytes that arrived.
* **When a future is dropped, move its buffer to the driver.** The driver frees it when the completion comes.
* **A cancel is a request.** It has its own completion. Wait for that of the read as well: `-ECANCELED`, or a
  normal result.
* **At shutdown, cancel all and wait for all**, before you free anything.
* **Closing the ring is not enough.** A mapping keeps it alive, as the table shows. Reads from a disk were not
  tested.
* **The same holds for the address, the `iovec` and the `msghdr`** that the operation points to.
* **Miri does not see the kernel's writes.** Test by dropping the future and then letting the data arrive.

Failure-mode check: **if this future is dropped now, who owns the buffer until the kernel is done?**

What a dropped future leaves undone in general is `[R:a-dropped-future-stops-at-its-await]`.
