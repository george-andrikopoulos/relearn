+++
tag = "R:a-path-is-not-a-string"
title = "Keep a path, an argument and a variable from the system as OsStr"
error_class = "Turning a file name, an argument or an environment variable into a String with unwrap or to_string_lossy, so that one name that is not Unicode ends the program or makes it act on a different file"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits fd 6c9e743; uv f385b7aa2; cargo 87fdf7660; rustup 7fac19df, ae1ca03c; qdrant 1abe3927e; helix 23907a06; nushell 3fa2e1679; vector 2485565b3; starship 5ee09aa4 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-path-is-not-a-string] + pack-detector:ast-grep[display-as-a-path]", uncovered = "a path put into a longer `format!`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Nine projects had fixed it. nushell panicked at start when one environment variable was not Unicode, whether it needed that variable or not."
+++

The system promises bytes on Unix and 16-bit units on Windows. It does not promise text.

```rust
for (key, value) in std::env::vars() { }       // panics if ANY variable is not Unicode
for (key, value) in std::env::vars_os() { }    // gives them all

cmd.arg(path);                                 // takes any AsRef<OsStr>: no conversion
cmd.arg(path.to_str().unwrap());               // panics for one user in ten thousand
```

Run on Rust 1.96 on Windows. Two different names that are not Unicode became the same text under
`to_string_lossy`. A path built from it opens another file, or none.

* **Take `&Path`, and pass `&Path` on.** `Command::arg`, `fs` and a `PathBuf` argument in `clap` need no
  `String`.
* **Use `args_os`, `vars_os` and `var_os`.** `env::args()` panics on such an argument as well.
* **Use `path.display()` only for people.** Never parse it, hash it, or use it as a key.
* **Where text is really needed, such as JSON, return an error that names the path** with `{path:?}`, or use an
  encoding that can be reversed.
* **For output that another program reads, write the bytes**, with a zero byte between names.
* **Skip the bad entry and not the whole list.** nushell first dropped all of `PATH` for one bad folder, and
  then could not find `cmd.exe`.
* **Forbid the short forms** in `clippy.toml` with `disallowed-methods`: `Path::to_str`,
  `Path::to_string_lossy`, `env::args`, `env::vars`.
* **Test with one bad name**: `OsStr::from_bytes(b"a\xff")` on Unix, `OsString::from_wide(&[0x61, 0xD800])` on
  Windows.

Failure-mode check, for each path that becomes text: **who reads it, a person or a program?**
