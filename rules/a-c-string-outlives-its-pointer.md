+++
tag = "R:a-c-string-outlives-its-pointer"
title = "Keep the owner of a string or buffer in a variable for as long as foreign code uses its pointer"
error_class = "Storing the pointer from `CString::new(text)?.as_ptr()`, whose string is freed at the end of that statement, so that the pointer dangles, or passing a Rust `&str` to code that expects a terminating NUL"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
source = "Commits git2-rs 262be4b, c01c276; rust-openssl ca248739, cc268677 -- read 2026-12-23, for what was added that day; the lint run with rustc 1.100.1"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-c-string-outlives-its-pointer] + type:held_ffi::call::with_c_str + compiler:rustc::dangling_pointers_from_temporaries", uncovered = "a C function that keeps the pointer after the call", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96 the compiler warned that the temporary `CString` was dropped at the end of the statement, and `CString::new(\"a\\0b\")` returned an error."
+++

```rust
let name = CString::new(name).map_err(|_| OpenError::NulInName)?;   // lives until the end of the scope
// SAFETY: `name` ends in a NUL and outlives the call, which does not keep the pointer.
let handle = unsafe { open_device(name.as_ptr()) };
```

* **The pointer lives to the end of the statement.** Used as an argument in that same statement it is valid.
  Stored with `let p = CString::new(t)?.as_ptr();` it dangles, and rustc says so
  (`dangling_pointers_from_temporaries`).
* **"No text" may come back as null.** `CStr::from_ptr(null())` is undefined behaviour, so the wrapper returns
  `Option`. git2-rs and rust-openssl each had to add the test.
* **A pointer keeps nothing alive.** The same holds for `Vec::as_ptr` and `Box`. A vector that grows also
  moves, which leaves earlier pointers dangling.
* **A `&str` has no NUL at its end.** Use `CString`, or a literal: `c"text"`.
* **A NUL inside the text cuts it short on the other side.** `CString::new` refuses it. For Windows
  strings check it yourself: a path checked as `ok.txt\0.exe` is not the path that is opened.
* **Windows takes UTF-16 with a NUL.** Use `OsStr::encode_wide().chain([0])`, not `str::encode_utf16`,
  for paths, since a path may hold what a `str` cannot. Call the `W` functions and not the `A` ones.
* **Text that arrives may be invalid.** Use `CStr::from_ptr(p).to_str()` and handle the error.
* **Read whether the function keeps the pointer.** If it does, the owner has to live as long, in a field
  beside the handle.
* **Who allocates also frees.** Return C's memory to C's `free`, and `CString::into_raw` to
  `CString::from_raw`.

Failure-mode check, for each `.as_ptr()`: **which variable owns this memory, and on which line does it
end?**
