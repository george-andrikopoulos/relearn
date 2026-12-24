---
name: domain-input-output
description: "Engineering discipline for working in input-output. Covers: a count of zero ends the loop; a hash map has no order; a key marks where each part ends; a mapped file can shrink; a path prefix ends at a separator; nested input has a depth limit; the last block can be full"
---

# domain: input-output rules

## Treat a read or a write of zero bytes as an end, because the next call gives zero again [R:a-count-of-zero-ends-the-loop]

> Partly held by type:house_types::Progress + pack-property:a_loop_ends_when_nothing_moves where the controls pack is installed; whether a loop that adds up its own count ends at zero is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rustls 27bce5de; futures-rs 92c78c2; redb 6d131f9; cloud-hypervisor b3a5a7a -- read 2026-12-23.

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

## Sort what comes out of a hash map before anyone sees the order [R:a-hash-map-has-no-order]

> Partly held by type:house_types::KeyMap + lint:clippy::disallowed_types[std::collections::HashMap] where the controls pack is installed; whether a hash map in another language, or inside a dependency, is walked to make an output is held by this instruction alone, and without the pack so is the whole rule.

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

## Build a key from several parts so that each part's end can be seen [R:a-key-marks-where-each-part-ends]

> Partly held by type:house_types::Key + pack-property:a_key_gives_its_parts_back where the controls pack is installed; whether a key joined as plain text marks where each part ends is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits traefik b5ace8eb; opentelemetry-collector 24210a76; pingora 51fb7e7; jaeger 74c1123 -- read 2026-12-23.

```text
"ab" + "c"   = "abc"
"a"  + "bc"  = "abc"          two different pairs, one key

"2:ab" + "c" and "1:a" + "bc"       the length comes first: always different
```

* **Use a structure as the key where the language allows it.** `struct { a, b string }` in Go and a tuple in
  Rust compare part by part.
* **Where it must be text or bytes, write each length before its value.** Write the number of values too, if
  it can change.
* **A separator works only if no part can contain it.** With `|`, the parts `a|b`, `c` and `a`, `b|c` are one
  key. The collector used a zero byte, and header values can bring one.
* **Do the same for a hash.** Two calls of `write` are one stream of bytes. Rust's `Hash` for `str` adds an
  end mark, and a raw `write(s.as_bytes())` does not.
* **Hashing a joined text does not help.** Equal texts have equal hashes.
* **Take the case seriously where a user picks a part**: a name, a header, a path. That person can choose the
  collision.
* **Say "absent" in another way than "empty".**
* **Test that `("ab", "c")` and `("a", "bc")` give two keys**, and with the separator inside a part.

Failure-mode check: **can I get the parts back from the key alone?** If not, two sets of parts can
share it.

Which values belong in the key at all is `[R:a-shared-cache-keys-on-all-that-shaped-the-answer]`.

## Expect a mapped file to shrink, and a write to it to find the disk full [R:a-mapped-file-can-shrink]

> Partly held by lint:clippy::disallowed_methods[memmap2::Mmap::map] + lint:clippy::disallowed_methods[memmap2::MmapMut::map_mut] where the controls pack is installed; whether anybody can shorten the file that the one allowed function maps is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits qdrant 41654cfb1; prometheus 5d82387c0; questdb 80722bfa9; go 8ab37b1baf; folly 5a8dade25, diffs read; prometheus 40eac6677, sqlite 0fbb50ee1 and influxdb 0fcab0207, messages or titles read -- read 2026-12-23.

A mapping has the length that you asked for. The file has the length that it has now. An access to a page past
the end of the file is a signal and not an error, and it ends the process.

```text
map 16 KB, then the file is cut to 5000 bytes      read page 2: SIGBUS
the same with MAP_PRIVATE                          read page 2: SIGBUS
byte 6000, past the end but in its last page       reads 0, with no error at all
64 MB file from ftruncate, on a 16 MB disk         write: SIGBUS after 16 MB
the same with posix_fallocate                      "No space left on device", before any write
map an empty file                                  mmap: Invalid argument
```

* **Reserve the space before you write through a mapping**: `posix_fallocate`, not `ftruncate`. Compare its
  result with 0. It returns the error number and leaves `errno` alone: on a full disk it gave 28, so `< 0` is
  never true.
  `ftruncate` makes a file with holes, and the disk is asked for blocks only when you write.
* **Map only files that nobody shortens.** Your writer makes a new file and renames it into place. Then the old
  mapping keeps the old file.
* **Ask the open file for its length, not the path.** qdrant took the length of a new file with the same name
  and grew the mapping of the old one.
* **Test every offset from the file against the mapped length**, count times size included. folly tested that
  one header fits, and then read them all.
* **Take an empty file as a case of its own.**
* **In Rust, state who can change the file in the `SAFETY` comment.** `Mmap::map` is `unsafe` for this reason,
  and the borrow checker cannot see another process.
* **Use `read` for a file that others own.** It returns a short count, and that you can handle.

Failure-mode check: **who else can shorten this file while it is mapped, and what happens to this process
then?**

Pages that are not there yet, though the file is, are `[R:allocated-is-not-resident]`.

## Test whether one path lies under another part by part, because /tenant1 is also the start of /tenant1234 [R:a-path-prefix-ends-at-a-separator]

> Partly held by type:house_types::Folder + pack-property:TestASiblingIsOutside where the controls pack is installed; whether a prefix test on plain texts ends at a separator is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits seaweedfs 05ed5c9a, 29981f8d; rclone f75008de0; fiber edb585be; mimir 226d3818; deno c026afebd -- read 2026-12-23.

```go
strings.HasPrefix("/tenant1234/x", "/tenant1")          // true

func under(p, dir string) bool {                        // both cleaned before
	rest, ok := strings.CutPrefix(p, strings.TrimSuffix(dir, "/"))
	return ok && (rest == "" || rest[0] == '/')
}
```

`under` gave true for `/tenant1` and `/tenant1/a`, and false for `/tenant1234/x`. It also gave the same with
`/tenant1/` as the folder, and true for everything under `/` (Go 1.27).

* **Write the test once, as a function with a name**, and use it for each permission, route and listing.
  seaweedfs repaired one place, and later the next.
* **In Rust, compare `Path` values.** `Path::starts_with` goes part by part and was false here.
  `str::starts_with` was true. They look the same in a call, so check the type.
* **Clean both sides first.** `/tenant1/../b` passes both tests, in Go and in Rust.
  `[R:a-path-has-one-form-before-it-is-judged]` says how.
* **Decide what an empty prefix means.** Here it lets everything in, and it is what an unset setting gives.
  For a permission, refuse it.
* **To open files in one folder, use `os.Root`** (Go 1.24) instead of a test on the text. It also stops links
  that lead out.
* **The same holds for every name with parts**: a host (`evil-example.com` ends with `example.com`), a key in
  a bucket, a topic, a test name.
* **Test with a sibling**: `a` and `ab`, one allowed and one not.

Failure-mode check: **is `/data-old` inside `/data` for this code?**

A redirect target is `[R:a-return-address-is-parsed-before-it-is-followed]`.

## Limit how deep input may nest before you follow it [R:nested-input-has-a-depth-limit]

> Partly held by pack-detector:parser-without-a-depth where the controls pack is installed; whether functions that call each other, or a walk over the parsed value, have a limit is held by this instruction alone, and without the pack so is the whole rule.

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

## Test with an input that fills the last block exactly [R:the-last-block-can-be-full]

> Partly held by type:house_types::blocks + pack-property:blocks_join_to_the_input_at_every_edge where the controls pack is installed; whether a loop or a division written by hand handles a full last block is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rclone 8f47b6746; rustup 929a14f7; atuin 46022a3 -- read 2026-12-23.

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

<!-- relearn:generated v0.8.1 sha256=ab7cb286d703519516244f1c1ceab973aad218e5621bad55c9ea695eca700558 rules=R:a-count-of-zero-ends-the-loop,R:a-hash-map-has-no-order,R:a-key-marks-where-each-part-ends,R:a-mapped-file-can-shrink,R:a-path-prefix-ends-at-a-separator,R:nested-input-has-a-depth-limit,R:the-last-block-can-be-full -- DO NOT EDIT; regenerate with `relearn build` -->
