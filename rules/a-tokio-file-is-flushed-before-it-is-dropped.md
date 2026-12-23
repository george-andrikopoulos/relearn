+++
tag = "R:a-tokio-file-is-flushed-before-it-is-dropped"
title = "Flush a tokio file or an async writer before you drop it, and read the result"
error_class = "Treating a write_all on a tokio File or BufWriter as finished when it returns, so that a later reader finds part of the data, or the error of the last write is never seen"
home = { kind = "domain", name = "tokio" }
created = "2026-12-23"
origin = "codified"
source = "Commits databend 908f0b42; Rocket 67ad831; datafusion d0d93117; cloud-hypervisor 562af12 -- read 2026-12-23"
status = { kind = "partial", by = "type:held::files::flushed + lint:clippy::disallowed_methods[R:a-tokio-file-is-flushed-before-it-is-dropped]", uncovered = "a file made by File::open or from std, a socket, and the writer of another crate", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it for tokio files, and a fourth for the standard BufWriter. With tokio 1.55, a write to a file that was open only for reading returned Ok."
+++

tokio writes to a file on another thread. `write_all` returns when the last part has been handed over, not
when it has been written.

```rust
let mut f = tokio::fs::File::create(&path).await?;
f.write_all(&data).await?;
f.flush().await?;                 // waits for the last write, and returns its error
```

| tokio 1.55, Windows | without `flush` | with `flush` |
|---|---|---|
| 20 MB, length read at once after the drop | too short in 3 of 100 | 0 of 100 |
| file opened only for reading | `write_all` is `Ok` | `PermissionDenied` |

With files of 100 kB no run was short in 200, so a small test does not show it. The lost error shows every time.

* **Call `flush().await?` after the last write**, on every path that counts as success.
* **For one whole buffer, use `tokio::fs::write`.** It does the write and returns the error. Rocket's repair was
  this.
* **A `tokio::io::BufWriter` that is dropped writes nothing of what it holds.** Three bytes gave a file with 0
  bytes. A destructor cannot wait.
* **`std::io::BufWriter` does write in its `Drop`, and throws the error away.** Call `flush()?` or
  `into_inner()?`.
* **For a pipe or a socket, use `shutdown().await`** when the other side waits for the end.
* **A flush is not a sync.** Data that must survive a power cut also needs `sync_all`
  (`[R:a-file-is-on-disk-before-its-name-points-to-it]`).
* **Test with a full disk or a read-only file**, and assert that the function returns an error.

Failure-mode check, for each writer: **which line would report that the last byte could not be written?**
