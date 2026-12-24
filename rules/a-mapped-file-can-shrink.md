+++
tag = "R:a-mapped-file-can-shrink"
title = "Expect a mapped file to shrink, and a write to it to find the disk full"
error_class = "Reading or writing a memory-mapped file as if it were ordinary memory, although a truncation, a replaced file or a full disk turns the access into SIGBUS, which no Result reports"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits qdrant 41654cfb1; prometheus 5d82387c0; questdb 80722bfa9; go 8ab37b1baf; folly 5a8dade25, diffs read; prometheus 40eac6677, sqlite 0fbb50ee1 and influxdb 0fcab0207, messages or titles read -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[memmap2::Mmap::map] + lint:clippy::disallowed_methods[memmap2::MmapMut::map_mut]", uncovered = "whether anybody can shorten the file that the one allowed function maps", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. qdrant and folly had read past the end of the mapped file, and Prometheus, QuestDB, SQLite and the Go linker changed to reserving the space before they write through a mapping. The example ran on kernel 6.6.114."
+++

A mapping has the length that you asked for. The file has the length that it has now. An access to a page past
the end of the file is a signal and not an error, and it ends the process.

```text
map 16 KB, then the file is cut to 5000 bytes      read page 2: SIGBUS
the same with MAP_PRIVATE                          read page 2: SIGBUS
byte 6000, past the end but in its last page       reads 0, with no error at all
64 MB file from ftruncate, on a 16 MB disk         write: SIGBUS after 16 MB
the same with posix_fallocate                      "No space left on device", before any write
map an empty file                                  mmap: Invalid argument
```

* **Reserve the space before you write through a mapping**: `posix_fallocate`, not `ftruncate`. Compare its
  result with 0. It returns the error number and leaves `errno` alone: on a full disk it gave 28, so `< 0` is
  never true.
  `ftruncate` makes a file with holes, and the disk is asked for blocks only when you write.
* **Map only files that nobody shortens.** Your writer makes a new file and renames it into place. Then the old
  mapping keeps the old file.
* **Ask the open file for its length, not the path.** qdrant took the length of a new file with the same name
  and grew the mapping of the old one.
* **Test every offset from the file against the mapped length**, count times size included. folly tested that
  one header fits, and then read them all.
* **Take an empty file as a case of its own.**
* **In Rust, state who can change the file in the `SAFETY` comment.** `Mmap::map` is `unsafe` for this reason,
  and the borrow checker cannot see another process.
* **Use `read` for a file that others own.** It returns a short count, and that you can handle.

Failure-mode check: **who else can shorten this file while it is mapped, and what happens to this process
then?**

Pages that are not there yet, though the file is, are `[R:allocated-is-not-resident]`.
