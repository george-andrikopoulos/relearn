+++
tag = "R:a-returned-length-is-checked-against-the-buffer"
title = "Check a length returned by foreign code against the buffer, in the right unit, before using it"
error_class = "Treating the number that a system call returns as the count of what it wrote, when it may be the size it needs, may or may not count the terminator, and may be in bytes or in characters"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
source = "Commits rust-openssl 1d109020, 5af6895c; rustix c9ad9d3 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-returned-length-is-checked-against-the-buffer] + lint:clippy::indexing_slicing + type:held_ffi::call::ask + pack-detector:ast-grep[slice-from-a-foreign-pointer]", uncovered = "a length counted in characters and used as bytes, and a length larger than the memory", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. On Windows 11 `GetSystemDirectoryW` asked for 20 characters and then reported 19 written; with a buffer of 3 it returned 20 again, which as a length would read far beyond the buffer."
+++

```rust
loop {
    let capacity = u32::try_from(buffer.len())?;
    // SAFETY: the pointer and the capacity describe `buffer`, counted in UTF-16 units.
    let returned = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), capacity) };
    if returned == 0 { return Err(io::Error::last_os_error().into()); }
    if returned < capacity { return Ok(OsString::from_wide(&buffer[..returned as usize])); }
    buffer.resize(returned as usize, 0);
}
```

* **Three answers in one number**: failure, written, or needed. Read the documentation for each function
  and handle all three.
* **Ask, allocate, and ask again, in a loop.** What is measured can grow between the two calls.
* **Characters or bytes?** Most `W` functions count UTF-16 units. The registry functions and many
  structures count bytes. Off by a factor of two is an overflow.
* **With the NUL or without?** Often with it when it says what it needs, and without it when it says what
  it wrote.
* **Slice with bounds checks**, `&buffer[..n]`, and never with `get_unchecked` or `from_raw_parts` on a
  number from outside. A wrong length is then a panic and not a leak of memory.
* **A length that a callback returns is also from outside**, even if the callback is safe Rust. rust-openssl
  passed it on to C, which read past the buffer and sent the bytes to the peer. Compare it with the length of
  the slice you handed out.
* **Convert lengths with `try_from`**, and compute sizes with `checked_mul`.
* **Give the pair to one function**: a slice in the signature makes a pointer with the wrong length
  impossible to pass.

Failure-mode check, for each returned length: **if this number were the largest possible, what would the
next line do?**
