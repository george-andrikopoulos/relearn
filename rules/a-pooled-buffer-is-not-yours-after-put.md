+++
tag = "R:a-pooled-buffer-is-not-yours-after-put"
title = "After Put, a pooled buffer belongs to someone else: copy out what you keep"
error_class = "Returning a buffer to a sync.Pool while a slice, a goroutine or a caller still refers to it, so that one request reads or overwrites the data of another"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits fasthttp 74a001d, 0098cd6, 7ce1896; nats-server d1b647e3, 960c45df; pebble 5ab34209; tracee 617f7026 -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Buffers + lint:relearnvet/poolescape", uncovered = "a callback or a called function that keeps a slice of the buffer", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In fasthttp a handler could read the body of the next request on the connection. In a small Go 1.27 program, a slice kept after Put changed to the next user's text."
+++

`Put` ends your right to the memory, and nothing checks that you stopped using it. The result is not a
crash: it is another customer's data.

```go
buf := pool.Get().(*bytes.Buffer)
buf.Reset()
defer pool.Put(buf)
encode(buf, v)
return bytes.Clone(buf.Bytes())   // not buf.Bytes(): that memory goes back to the pool
```

* **Copy before you `Put`** whatever leaves the function: a return value, a map entry, a log field, a
  string made with `unsafe`.
* **Know who still holds it.** `Write` may keep the slice in a writer of your own, and an encoder may go on
  in a goroutine after `Write` returned. Wait for that to end, then `Put`.
* **When a new reader appears, ask the question again.** Pebble's buffer was safe until a new feature
  began to read it later.
* **`Reset` on `Get`, not only before `Put`.** An error path that skips the reset gives the next user your
  bytes.
* **`Put` once, on one path.** Two `Put` calls give one buffer to two users.
* **If you are not sure, do not put it back.** The garbage collector is always correct. A lost buffer
  costs an allocation.
* **Pool only after a profile shows the need**, and drop buffers that grew very large.
* **Test under `go test -race` with many goroutines**, each checking that it reads only its own data.

Failure-mode check: **after this `Put`, which slice, goroutine or caller can still reach the memory?**

Why a slice still reaches it is `[R:a-slice-shares-its-backing-array]`. In Rust the borrow checker refuses
this.
