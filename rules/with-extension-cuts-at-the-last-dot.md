+++
tag = "R:with-extension-cuts-at-the-last-dot"
title = "Add an extension with with_added_extension or format!, because with_extension replaces what follows the last dot"
error_class = "Calling Path::with_extension on a name that has no extension but contains a dot, so that part of the name is lost and two files can get one path"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits pixi c3aec7e; deno 366b2f1ed; tauri b52da29; rust f7c51a2d2f -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[std::path::Path::with_extension,std::path::PathBuf::set_extension]", uncovered = "file_stem and extension, which cut a version at the same dot", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Rust projects had fixed it, the compiler among them. In deno a program named my-app-2.9.2 looked for its library under my-app-2.9.so."
+++

```rust
Path::new("my-app-2.9.2").with_extension("so");          // my-app-2.9.so
Path::new("my-app-2.9.2").with_added_extension("so");    // my-app-2.9.2.so
dir.join(format!("{name}.so"));                          // my-app-2.9.2.so
```

Run on Rust 1.96. `foo-1.2.1` and `foo-1.2.2` both become `foo-1.2.json`, so one cache entry overwrites the
other.

* **Use `with_extension` only to exchange an extension** that you know is there, such as `.rs` for `.d`.
* **To add one, use `with_added_extension`** (Rust 1.91),
  or build the name with `format!` before it becomes a path.
* **Expect dots in names that people or packages choose**: versions, domains, `my.package`, hashes with a
  suffix.
* **The same holds for `file_stem` and `extension`.** The stem of `a.tar.gz` is `a.tar`, and the "extension" of
  `my-app-2.9.2` is `2`.
* **Put a name with a version in the test**, and test that two versions give two paths.

Failure-mode check: **what does this return for the name `app-1.2`?**

Go's `filepath.Ext` cuts at the last dot too.
