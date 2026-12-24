+++
tag = "R:a-count-of-zero-ends-the-loop"
title = "Treat a read or a write of zero bytes as an end, because the next call gives zero again"
error_class = "Adding the returned count to an offset and looping until all is done, without a case for zero, so that the loop turns for ever at the end of a file or when the writer takes nothing"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits rustls 27bce5de; futures-rs 92c78c2; redb 6d131f9; cloud-hypervisor b3a5a7a -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Progress + pack-property:a_loop_ends_when_nothing_moves", uncovered = "whether a loop that adds up its own count ends at zero", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Rust projects had fixed it. In redb a read past the end of a file never returned on Windows. The loop needs one whole core and writes no message."
+++

```rust
while off < data.len() {
    match w.write(&data[off..])? {
        0 => return Err(io::ErrorKind::WriteZero.into()),    // without this line it never ends
        n => off += n,
    }
}
```

With a writer that always takes 0 bytes, the loop without the line was still at 0 after a million calls (Rust
1.96). `write_all` returned `WriteZero` after one.

* **Use the function that knows this**: `write_all`, `read_exact`, `read_to_end`, `io::copy`. In Go use
  `io.ReadFull` and `io.Copy`. Write the loop only where they do not fit.
* **In Go, a `Read` that gives `0, nil` is not the end.** Only `io.EOF` is. A loop that stopped at zero got `ab`
  from a reader that `io.ReadAll` read as `abcd`.
* **On a datagram socket, zero is an empty packet.** The next read gave the next packet.
* **In your own loop, handle three cases**: an error, zero, and a count.
* **Name the end by what you expected.** In the middle of a record it is `UnexpectedEof`. At its start it is
  the normal end.
* **Retry on `Interrupted`, and wait for readiness on `WouldBlock`.** Zero is neither of them.
* **An empty buffer also gives zero.** `read(&mut [])` returned `Ok(0)` with data still there. Do not call it
  with one, and do not take that zero for the end.
* **A loop must have progress in each turn.** Compare the offset before and after, and stop when it is the same.
* **Test with a writer that returns 0, and with a file that is shorter than its header says.**

Failure-mode check, for each loop that adds a count: **which line runs when the count is zero, again and
again?**

A block that is empty at the end is `[R:the-last-block-can-be-full]`.
