+++
tag = "R:the-last-block-can-be-full"
title = "Test with an input that fills the last block exactly"
error_class = "Taking a short block or page as the only sign of the end, so that an input whose length is an exact multiple of the block size gets an empty extra block or loses its last one"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits rclone 8f47b6746; rustup 929a14f7; atuin 46022a3 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::blocks + pack-property:blocks_join_to_the_input_at_every_edge", uncovered = "whether a loop or a division written by hand handles a full last block", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. One Go project and two Rust projects had fixed it. rclone sent an empty last part, which the server refused; atuin left out the last record; rustup did not report the last read."
+++

Most lengths leave a rest. One length in every block size does not, and a test with a random length seldom
hits it.

| 4 bytes a block | 7 bytes | 8 bytes | 0 bytes |
|---|---|---|---|
| ends on the first short block | 4, 3 | 4, 4, **0** | **0** |
| skips an empty block | 4, 3 | 4, 4 | none |

Run on Go 1.27 with `io.ReadFull`.

* **Handle the data and the end as two questions**: first "did I get anything", then "is this the end".
* **Decide what an empty input gives**: no blocks, or one that is empty. Some services need one, and some
  refuse it.
* **Say what a number means in its name.** atuin mixed "the last record that the other side has" with "the
  first one that it does not have". `first_missing` leaves no place for a plus one.
* **Write a range as start included, end not included.** Then the length is `end - start`, and the next range
  begins at `end`.
* **Count blocks with `len.div_ceil(size)`**, not with `len / size + 1`.
* **Test with 0, 1, size - 1, size, size + 1 and twice the size**, with a small block size, and compare the
  joined blocks with the input.

Failure-mode check: **what does this do when the input is exactly one block long?**

Pages from a service that names the next page are `[R:a-list-comes-in-pages]`.
