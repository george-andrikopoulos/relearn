+++
tag = "R:a-string-is-cut-at-a-char-boundary"
title = "Cut a string where a character ends, never at a byte you counted"
error_class = "Slicing or inserting in a str at a byte position taken from a limit, a cursor or a column, so that the first accented letter or emoji at that place makes the program panic"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits nushell 4c8bc5868, d52c66f0a; influxdb 92133efbc; cargo 016f414a5; qdrant e941be438, ce468c04f; vector ef57b2316; uv 4861b285b; polars 8b8dc1e82 -- and in Go alertmanager f0f37b91 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::string_slice + lint:clippy::disallowed_methods[R:a-string-is-cut-at-a-char-boundary]", uncovered = "a cut between characters that a reader sees as one", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six Rust projects had fixed it. In Rust 1.96, taking the first byte of a one-letter accented string panicked."
+++

A `&str` is indexed in bytes, and `&s[..n]` panics when `n` is inside a character. English test data
never finds it.

```rust
let short = &line[..80];                      // panics on some input

fn truncate(s: &str, max: usize) -> &str {    // at most max bytes, always whole characters
    let mut end = max.min(s.len());
    while !s.is_char_boundary(end) { end -= 1; }
    &s[..end]
}
```

* **For a prefix, a suffix or a separator, use the methods that return strings**: `strip_prefix`,
  `split_once`, `split_at_checked`. They leave no position to get wrong.
* **Use `s.get(a..b)` where the position comes from elsewhere.** It gives `None` instead of a panic.
* **Say in the name which unit you hold**: `byte_pos`, `char_pos`, `column`. nushell kept a cursor in
  characters and passed it to `String::insert`, which takes bytes. A newtype makes that an error.
* **Move a cursor by `c.len_utf8()`**, never by one.
* **Do not compare `len()` with a limit and then cut by `chars()`.** One counts bytes, the other does not.
* **What a reader sees as one character can be several.** To cut for display, use grapheme clusters.
* **Work on `&[u8]`** when the data is bytes that look like text, such as a log line of unknown encoding.
* **Test each cut with `"é"`, a flag emoji and the empty string.**

Failure-mode check, for each index into a string: **who computed this number, and in which unit?**

In JavaScript the same mistake gives a broken character and no error:
`[R:a-string-is-counted-in-code-units]`.
