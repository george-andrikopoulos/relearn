+++
tag = "R:an-iterator-drops-the-errors-it-is-told-to-skip"
title = "Collect into a Result: flat_map, flatten, filter_map with ok and while let Ok all throw the errors away"
error_class = "Calling flat_map or flatten on Results, .ok() in a filter_map, or while let Ok on a reader, so that a failed item disappears and the shorter result counts as complete"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits zebra f2ec7e5; datafusion b09205af; nushell f9c465236; qdrant d73f359db; deno 49a1c401e -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:ast-grep[lost-error] + lint:clippy::disallowed_methods[std::iter::Iterator::flat_map] + type:held::results::NoLostErrors", uncovered = "an ok() in a called function, a flatten() on a variable in a file without the guard, and an if let Ok with no else", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five Rust projects had fixed it. qdrant ended an upload as complete after a read error, so the stored snapshot was cut; zebra left failed transactions out of a sum of money."
+++

A `Result` is also an iterator, with one item for `Ok` and none for `Err`. So a `flat_map` over a function
that can fail compiles, and skips what failed.

```rust
let v = ["1", "x", "3"];
v.iter().flat_map(|s| s.parse::<i64>()).sum::<i64>();              // 4
v.iter().map(|s| s.parse::<i64>()).sum::<Result<i64, _>>();        // Err(invalid digit)
v.iter().map(|s| s.parse::<i64>()).collect::<Result<Vec<_>, _>>(); // Err(invalid digit)
```

Run on Rust 1.96. In zebra the function itself returned a `Result`, and the
failed item did not reach it.

* **Use `map`, and collect or sum into a `Result`.** It stops at the first error. `try_fold` does the same
  with a state.
* **Read with `read_to_end`, `io::copy` or `match`.** `while let Ok(n) = r.read(..)` takes an error
  for the end: in a trial it returned 2 bytes and no error. At the real end `read` gives `Ok(0)`, so without a
  `break` on zero the loop never ends (`[R:a-count-of-zero-ends-the-loop]`).
* **If one bad item may be skipped, say so in the code**: a `match` that counts it and writes a log line with
  its name. Return the count with the result.
* **Search for `.ok()?`, `.flatten()`, `filter_map(Result::ok)` and `if let Ok`** without an `else`. Ask of
  each what the user sees when it is an `Err`. deno left files with unusual names out of its listing.
* **Do not count on Clippy.** It was silent for the `flat_map` and the `filter_map` here.
  `lines_filter_map_ok` proposes `map_while(Result::ok)`, which ends the loop and still hides the error.
* **Test with a bad item in the middle**, and assert that the caller gets the error.

Failure-mode check: **if the third item fails, how does the caller learn that there is one item less?**

A receiver in `while let Ok` is `[R:a-lagging-receiver-is-not-a-closed-one]`.
