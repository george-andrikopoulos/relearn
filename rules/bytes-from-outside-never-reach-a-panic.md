+++
tag = "R:bytes-from-outside-never-reach-a-panic"
title = "Data from outside the process is decoded only with calls that return an error"
error_class = "Decoding a packet, file or column with `buf.get_u32()`, `bytes[a..b]`, `unwrap()`, date arithmetic with `+`, or a capacity taken from the input, so that one short or hostile message stops the task or the process"
home = { kind = "domain", name = "rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits sqlx 4161768c, 88dbe513, f574e07d; quinn 655a8ad0; vector 26be0f103; uv db0000929 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::indexing_slicing + lint:clippy::disallowed_methods[R:bytes-from-outside-never-reach-a-panic] + pack-property:every-prefix-is-an-error", uncovered = "a panic inside a dependency that decodes the bytes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three Rust projects had fixed it. Most of those panics were not an `unwrap`, so `[R:no-unwrap-in-production]` and its hook do not see them. With bytes 1.12, `get_u32` on two bytes panics and `try_get_u32` returns an error."
+++

Many calls that look safe panic when the data is short or out of range, and none of them says
`unwrap`:

```rust
let n = buf.get_u32();                  // panics on fewer than 4 bytes
let name = &packet[at..at + len];       // panics past the end
let day = epoch + delta;                // panics out of range: std, chrono and time
let rows = Vec::with_capacity(count);   // panics or aborts: the sender chose `count`

let n = buf.try_get_u32()?;
let end = at.checked_add(len).ok_or(Error::BadLength { len })?;
let name = packet.get(at..end).ok_or(Error::Short { at, len })?;
let day = epoch.checked_add(delta).ok_or(Error::DateOutOfRange)?;
if count > MAX_COLUMNS { return Err(Error::TooMany { count }); }
```

* **Use the form that returns an error**: `try_get_*`, `get(range)`, `checked_add`, `try_from`.
* **Treat your own database and your own files as outside.** PostgreSQL sends `infinity` for a date and
  `24:00:00` for a time, and both are valid there.
* **Check a claimed count against a limit before reserving memory for it**, and limit the total when a
  message comes in parts.
* **Write the conversion as `TryFrom`** when any input has no answer. A `From` that can panic hides it
  from every caller.
* **Test every prefix.** Take one good message and decode each shorter piece of it. All must return an
  error. sqlx added this test with its fix (4161768c).
* **Fuzz a decoder that a stranger can reach** with `cargo fuzz`.

Failure-mode check, for each line that reads the input: **if the sender chose these bytes to hurt me,
does this line return?**

`[R:parse-dont-validate]` is where the decoded value goes next. `[R:no-unwrap-in-production]` holds the
one form of this that a search can find.
