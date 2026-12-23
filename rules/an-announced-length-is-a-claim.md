+++
tag = "R:an-announced-length-is-a-claim"
title = "Read what arrives, up to a limit: a length in the input is only a claim"
error_class = "Allocating, reading or indexing by a length or count that came from the other side, so that a few bytes make the program reserve gigabytes, panic, or read past the data"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits go-redis ea914d1; pebble 0ce8e60f; pgx 83ffb3c; rclone efc8adb0e; go a5a336cda2 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearnvet/claimedlen + type:held.ReadAnnounced + pack-property:heldtest.Bounded", uncovered = "a length that is parsed by hand or comes through a parameter, in a decoder without a fuzz target", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five Go projects had fixed it. In rclone a client that declared a huge part and sent no body made the server reserve all of it. With Go 1.27, two bytes that announced 60 MB made the first form allocate 60 MB and the second less than one; a length near the largest integer made make panic."
+++

```go
buf := make([]byte, announced)          // wrong: two bytes reserve 60 MB, and a huge value panics
_, err := io.ReadFull(r, buf)

if announced > maxBody {                // right: refuse first
	return nil, errTooLong
}
var buf bytes.Buffer                    // then grow with what really arrives
if _, err := io.CopyN(&buf, r, int64(announced)); err != nil {
	return nil, fmt.Errorf("read body: %w", err)
}
```

* **Compare with a limit of your own before anything else**, in the unsigned type it came in.
* **Grow with the data.** A single `make` is fine for a small length, up to a megabyte for example.
* **A count is worse than a length.** One element in the input can be a hundred bytes in memory. Limit
  the count by the bytes that are left.
* **Never call `io.ReadAll` on something from outside without a limit.** For a request use
  `http.MaxBytesReader`, which reports the excess.
* **`io.LimitReader` cuts without an error.** Read one byte more than the limit, and refuse if you get it.
* **Limit what is unpacked, not what is packed**, and limit depth and the number of entries.
* **The other side is anyone**: a server you call, a file on the disk, a peer in the cluster.
* **Fuzz it.** `go test -fuzz` finds a panic in a decoder quickly.

Failure-mode check: **what is the most memory that ten bytes from outside can make this function use?**

The arithmetic is `[R:an-integer-conversion-wraps-silently]`. The Rust form is
`[R:bytes-from-outside-never-reach-a-panic]`.
