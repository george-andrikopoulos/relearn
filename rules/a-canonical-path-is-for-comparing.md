+++
tag = "R:a-canonical-path-is-for-comparing"
title = "Do not canonicalize a path that you will show, store or hand on"
error_class = "Calling canonicalize only to make a path absolute, so that symbolic links are replaced, a file that does not exist yet is an error, and on Windows a path with \\\\?\\ in front reaches a tool or a user"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits starship 1a8aa96b; alacritty 7dc4062; wezterm 57b10ac0; bevy 920e77bc3, 9bcaad7b4; zed a51d23c93, 356954103; cargo d82b59696; nushell e925073e7, 5e7b65051; ruff 3d4b0559f; deno d5355821c; helix d04288e0 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-canonical-path-is-for-comparing]", uncovered = "a canonicalize that a crate wraps under a name of its own", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Eight projects had fixed it. nushell and bevy replaced the call in many places at once. In helix and bevy the mistake was also the other half: one side of a comparison was canonical and the other was not."
+++

```rust
let here = std::env::current_dir()?;               // C:\work
here.canonicalize()?;                              // \\?\C:\work
here.canonicalize()?.starts_with(&here);           // false
Path::new("not/yet").canonicalize();               // Err(NotFound)
std::path::absolute("not/yet")?;                   // C:\work\not\yet
```

Run on Rust 1.96 on Windows.

* **To make a path absolute, use `std::path::absolute`** (Rust 1.79). It does not touch the disk, keeps links,
  and works before the file exists. On Unix it keeps `..` as it is.
* **Canonicalize to answer one question: is this the same file?** Do it to both sides, at the moment of the
  comparison, and throw the result away.
* **Keep the path as the user wrote it** for messages, for a configuration file, and for the programs you
  start. Many tools cannot use the `\\?\` form. The `dunce` crate removes it where that is safe.
* **A link is often there on purpose.** A program that looks at the name or the folder it was started from
  finds another one after the link is followed.
* **A check against a root folder needs the canonical form of both**, or a link leads out of it. The file can
  also change between the check and the use.
* **Forbid `Path::canonicalize` and `fs::canonicalize`** in `clippy.toml`, and allow it in the one function that
  compares.
* **Test with a link to the folder**, and on Windows.

Failure-mode check, for each `canonicalize`: **is the result compared with another canonical path and then
dropped, or does it go somewhere?**

The test side of this is `[R:xplat-fixtures]`.
