+++
tag = "R:a-rename-stays-on-one-file-system"
title = "Make the temporary file in the folder where it will end, because a rename cannot cross file systems"
error_class = "Writing a temporary file in the system's temporary folder and renaming it to its place, which fails where the two are on different file systems, as in a container or with /tmp in memory"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits zed 6bd235c1a; pocketbase 7a3223e; tauri fd125f7; ollama 88738b3 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Staged + lint:clippy::disallowed_methods[std::env::temp_dir] + lint:clippy::disallowed_methods[tempfile::NamedTempFile::new]", uncovered = "whether a script, or a temporary folder from a setting, is on the target's file system", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Two Rust and two Go projects had fixed it. In zed no extension could be installed when the cache folder was a file system of its own."
+++

```text
wrong:  tmp = new file in /tmp;            write tmp;  rename(tmp, /data/config.json)
right:  tmp = new file in /data;           write tmp;  rename(tmp, /data/config.json)
```

On Linux the first form gave `rename /tmp/x.part /dev/shm/x: invalid cross-device link`. It works on the machine
of the author, where both are one disk.

* **Make the temporary file beside its target**: `os.CreateTemp(filepath.Dir(target), ...)` in Go,
  `NamedTempFile::new_in(dir)` in Rust. It also has room there if the target has.
* **For a whole folder, keep a `staging` folder inside the data folder.** zed and pocketbase did that. Leave it
  out of backups and listings.
* **A fallback that copies is not a rename.** A reader can see half of the file. Copy to a temporary name beside
  the target, sync it, and rename that.
* **Two mounts count as two, also of one disk.** Between two bind mounts with the same device number the rename
  gave `EXDEV`. So do not compare `st_dev`: try the rename.
* **A file that is itself a mount cannot be replaced.** A bind-mounted file, as containers use for
  settings, gave `EBUSY`. Mount its folder.
* **Set the mode before the rename.** `os.CreateTemp` makes the file 0600, and the target gets that.
* **Do not hide the error.** `EXDEV`, or `ErrorKind::CrossesDevices`, says what is wrong. "File not found" sends
  people the wrong way.
* **Remove what an interrupted run left behind**, at the start, by its name pattern.
* **Test with a target on another file system.** In a Linux container, `/dev/shm` is one.

Failure-mode check: **are these two paths on one file system on every machine, also with a mounted volume?**

What must be synced before and after the rename is `[R:a-file-is-on-disk-before-its-name-points-to-it]`.
