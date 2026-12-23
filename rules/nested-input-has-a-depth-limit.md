+++
tag = "R:nested-input-has-a-depth-limit"
title = "Limit how deep input may nest before you follow it"
error_class = "Following nested or linked input with a function that calls itself and no limit, so that a few thousand opening brackets, or a loop in the data, use up the stack and end the whole process"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits ripgrep 48242a7; helix 475345df; deno 6a9963a96; just bfceb8f; qdrant e99c1f009; meilisearch 1ad880002; nushell 00469de93; polars a51beee6d; wezterm 29d01fc8; go-redis 2366014; vault eedc2b742; go 6a6d115f9a -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:parser-without-a-depth", uncovered = "whether functions that call each other, or a walk over the parsed value, have a limit", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Eight projects had fixed it, and four more changed a limit or a message that was there already. Go's encoding/asn1 got CVE-2026-33818 for it. In go-redis a hostile server could end its clients, and in wezterm the input was the process table, with a loop in it."
+++

A stack that is used up is not an error you can catch in Go or Rust. The process ends, with every other
request in it.

```rust
fn value(input: &mut Input, depth: u32) -> Result<Value, Error> {
    let depth = depth.checked_sub(1).ok_or(Error::TooDeep { limit: MAX_DEPTH })?;
    match input.peek()? { b'[' => list(input, depth), _ => scalar(input) }
}
```

A small reader without the limit, given 5,000,000 `[` in a debug build on Rust 1.96, printed
`has overflowed its stack` and ended. `serde_json` answered `recursion limit exceeded` at column 128. Go's
`encoding/json` refused 20,000 levels with `exceeded max depth`.

* **Pass the remaining depth as an argument**, and return an error at zero. The limit goes in one named
  constant.
* **Choose the limit from the stack you run on.** A debug build and a worker thread have less room.
  meilisearch had a limit and had to lower it when its parser grew.
* **Data that points to other data can point back.** Keep the set of visited nodes.
* **Look at everything that walks the tree**: the printer, the comparison, the copy. In Rust a long chain of
  `Box`es can use up the stack in its own `Drop`.
* **Say "too deep" in the error.** polars reported a syntax error for a query that was only deep.
* **Test at the limit, one past it, and at 100,000**, on the smallest stack you support.

Failure-mode check, for each function that calls itself: **who decides how often, and what stops them?**

A length from outside is `[R:an-announced-length-is-a-claim]`.
