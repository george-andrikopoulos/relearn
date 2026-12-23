+++
tag = "R:a-hash-map-has-no-order"
title = "Sort what comes out of a hash map before anyone sees the order"
error_class = "Walking a hash map to write a file, choose a winner, build a key or compare a result, so that the output changes from run to run and a choice between equals falls differently each time"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits terraform 48aa56a3; helm 6991a0a5; tools fe90550fe; client-go d54b530c; vault 1bf1ea212; temporal 0223ca6fd; gvisor 439868ff1; swc 62f7f655a9; meilisearch 9eaf048a0; nomad 709f20c04 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::KeyMap + lint:clippy::disallowed_types[std::collections::HashMap]", uncovered = "whether a hash map in another language, or inside a dependency, is walked to make an output", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Ten projects had fixed it. In temporal the order of a map decided which version of a worker was chosen. In gvisor two builds of one source differed."
+++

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
