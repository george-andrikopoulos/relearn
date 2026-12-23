---
name: domain-input-output
description: "Engineering discipline for working in input-output. Covers: a hash map has no order; nested input has a depth limit"
---

# domain: input-output rules

## Sort what comes out of a hash map before anyone sees the order [R:a-hash-map-has-no-order]

> Written down from Commits terraform 48aa56a3; helm 6991a0a5; tools fe90550fe; client-go d54b530c; vault 1bf1ea212; temporal 0223ca6fd; gvisor 439868ff1; swc 62f7f655a9; meilisearch 9eaf048a0; nomad 709f20c04 -- read 2026-12-23.

Go and Rust change the order on purpose. A test with one entry never shows it.

```go
for name := range handlers { fmt.Fprintln(out, name) }                               // a new order each time
for _, name := range slices.Sorted(maps.Keys(handlers)) { fmt.Fprintln(out, name) }  // one order
```

A map of four keys gave four orders in 100 walks on Go 1.27.5. In Rust 1.96, 100 `HashMap`s with the same
five keys gave 69.

* **Sort where the order gets out**: a file, a list for a person, a hash, a signature, a cache key, a message.
* **In Rust, use `BTreeMap` for such data**, or `IndexMap` to keep the order of insertion. The type then says
  that the order counts, and nobody can forget to sort.
* **Never take "the first match" from a map.** If two entries fit, name the rule that decides, and give equals
  a second key.
* **Two machines that must reach the same state may not walk a map.** The clock is out for the same
  reason: a semgrep rule in nomad forbids `time.Now()` in its replicated state.
* **A sum of floats depends on the order too.** So does which error is reported first.
* **Test with ten entries, and run it 20 times**: `go test -count=20`.

Failure-mode check, for each loop over a map: **if the order were reversed, what would a person or another
program see?**

Rows from a database have the same property: `[R:rows-have-no-order-unless-asked]`. Which order to choose is
`[R:order-by-explicit-rank]`.

## Limit how deep input may nest before you follow it [R:nested-input-has-a-depth-limit]

> Written down from Commits ripgrep 48242a7; helix 475345df; deno 6a9963a96; just bfceb8f; qdrant e99c1f009; meilisearch 1ad880002; nushell 00469de93; polars a51beee6d; wezterm 29d01fc8; go-redis 2366014; vault eedc2b742; go 6a6d115f9a -- read 2026-12-23.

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

<!-- relearn:generated v0.1.0 sha256=a51e713b8338b7d1225ea8dfc45cc6356f592947867590f13d404158be9afcf8 rules=R:a-hash-map-has-no-order,R:nested-input-has-a-depth-limit -- DO NOT EDIT; regenerate with `relearn build` -->
