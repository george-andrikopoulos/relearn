+++
tag = "R:a-file-is-on-disk-before-its-name-points-to-it"
title = "Sync a file before you rename it, and sync its directory before you rely on the new name"
error_class = "Renaming a new file into place, or writing a marker that names it, before the file and its directory entry are on the disk, so that a power cut leaves a name that points to nothing or to old content"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits etcd cf31e1f60, 780ec6178; pebble 79b311b8, 15b500fb, d9a912e8; prometheus 5ea6bdca1, e46ec89de; neon f3e4f85e, cde1654d; tantivy c3cc9340; raft-engine 29a4e7c -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Staged + lint:clippy::disallowed_methods[std::fs::rename] + lint:name-before-the-bytes-js", uncovered = "a file written in place, a rename in a script, and the sync of the folder", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five storage projects in two languages had fixed a missing or misplaced sync. No power cut was simulated here, so the order rests on their commits and on fsync(2)."
+++

A rename is atomic for a program that reads the folder. It says nothing about what is on the disk
after a power cut. Syncing a file does not sync the folder entry that names it.

```text
write  data.tmp
sync   data.tmp                 the content is on the disk
rename data.tmp -> data
sync   the folder               the name is on the disk
write and sync the marker       only now may anything say "use data"
```

* **Sync the file before the rename**, and stop if the sync fails. A failed sync can drop the data, so
  a second try that succeeds proves nothing. neon ends the process instead.
* **Sync the folder after the rename**, not the file again. neon had synced the wrong one.
  Windows refuses the call: Go says `Access is denied`. Skip it there, and only there.
* **Sync before you write whatever refers to it**: a marker, a manifest, a log record. Pebble created
  a file and its marker, then synced the folder once, and a crash could keep only the marker.
* **Do the same when the file already exists.** A retry that finds it does not know that the earlier
  attempt reached its last sync.
* **Use a library that names this**, and read what its `sync` or `flush` does. A flush often reaches
  only the operating system. One engine's own `sync()` did not sync the active log.
* **Skip it on purpose for what can be made again**: a cache, a build output. Each sync costs
  milliseconds. Say so in a comment.

Failure-mode check: **if the power went now, which names on the disk would point to something that is
not there?**

The temporary file has to be on the same file system: `[R:a-rename-stays-on-one-file-system]`.
The shell form, for readers and not for power cuts, is `[R:a-redirect-empties-its-target-first]`.
`[R:a-state-is-recorded-before-it-is-announced]` is the same order in memory.
