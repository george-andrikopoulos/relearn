---
name: domain-rust-std
description: "Engineering discipline for working in rust-std. Covers: a canonical path is for comparing; a closed pipe is a normal end; a comparator is a total order; a path is not a string; a refcell borrow ends before other code runs; a string is cut at a char boundary; an exit runs no destructor; an iterator drops the errors it is told to skip; an unsigned subtraction checks first; the lowest integer has no positive; with extension cuts at the last dot"
---

# domain: rust-std rules

## Do not canonicalize a path that you will show, store or hand on [R:a-canonical-path-is-for-comparing]

> Partly held by lint:clippy::disallowed_methods[R:a-canonical-path-is-for-comparing] where the controls pack is installed; a canonicalize that a crate wraps under a name of its own is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits starship 1a8aa96b; alacritty 7dc4062; wezterm 57b10ac0; bevy 920e77bc3, 9bcaad7b4; zed a51d23c93, 356954103; cargo d82b59696; nushell e925073e7, 5e7b65051; ruff 3d4b0559f; deno d5355821c; helix d04288e0 -- read 2026-12-23.

```rust
let here = std::env::current_dir()?;               // C:\work
here.canonicalize()?;                              // \\?\C:\work
here.canonicalize()?.starts_with(&here);           // false
Path::new("not/yet").canonicalize();               // Err(NotFound)
std::path::absolute("not/yet")?;                   // C:\work\not\yet
```

Run on Rust 1.96 on Windows.

* **To make a path absolute, use `std::path::absolute`** (Rust 1.79). It does not touch the disk, keeps links,
  and works before the file exists. On Unix it keeps `..` as it is.
* **Canonicalize to answer one question: is this the same file?** Do it to both sides, at the moment of the
  comparison, and throw the result away.
* **Keep the path as the user wrote it** for messages, for a configuration file, and for the programs you
  start. Many tools cannot use the `\\?\` form. The `dunce` crate removes it where that is safe.
* **A link is often there on purpose.** A program that looks at the name or the folder it was started from
  finds another one after the link is followed.
* **A check against a root folder needs the canonical form of both**, or a link leads out of it. The file can
  also change between the check and the use.
* **Forbid `Path::canonicalize` and `fs::canonicalize`** in `clippy.toml`, and allow it in the one function that
  compares.
* **Test with a link to the folder**, and on Windows.

Failure-mode check, for each `canonicalize`: **is the result compared with another canonical path and then
dropped, or does it go somewhere?**

The test side of this is `[R:xplat-fixtures]`.

## End quietly when the reader of your output has gone [R:a-closed-pipe-is-a-normal-end]

> Partly held by lint:clippy::print_stdout + pack-test:held::output::run_tool where the controls pack is installed; a `writeln!` whose BrokenPipe is reported as a failure is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits clap 329fe4a2; helix 8702aaae; ruff 96e7f3f96, 90dc7438e; just d900192; bat a9b112b; fd 2ea23c0; hyperfine c0b3834; vector f2f39c0f9; deno da3c9ec69; rustup a91bc758 -- read 2026-12-23.

`println!` panics when the write fails. Rust programs ignore SIGPIPE, so a closed pipe does not end them as it
ends a C program. They see the error.

```rust
fn run() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for row in rows() { writeln!(out, "{row}")?; }
    out.flush()                                              // an error at the end is an error too
}
fn main() -> io::Result<()> {
    match run() {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}
```

With `| head -1` on Rust 1.96, a loop of `println!` panicked with `failed printing to stdout` and exit code
101. The program above printed one row and exited with 0.

* **Write results to a locked, buffered writer, and return its errors.** `println!` takes the lock and
  flushes on every line.
* **Handle `BrokenPipe` in one place, in `main`.** Other write errors, such as a full disk, still fail.
* **Call `flush` yourself.** When a `BufWriter` is dropped, it ignores the error.
* **Check the side paths**: `--help`, a list of themes, a second command, a progress bar. bat and ruff each
  had to fix one of those in a commit of its own.
* **Turn on `clippy::print_stdout`** in a command line tool, so that a new `println!` is a decision.
* **Test it**: start the program, read one line, close the pipe, and check the exit code.

Failure-mode check: **what does this program print, and what does it exit with, under `| head -1`?**

## A comparator gives one consistent order, or the sort may panic [R:a-comparator-is-a-total-order]

> Partly held by lint:clippy::disallowed_methods[std::cmp::PartialOrd::partial_cmp] + lint:clippy::derive_ord_xor_partial_ord + pack-property:held::testing::is_an_order where the controls pack is installed; a hand-written `Ord` or closure that contradicts itself and has no property test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hickory-dns dbbd8be3; vector 582fd3cfd; nushell 12f7273ab -- read 2026-12-23.

Since Rust 1.81 the standard sort may panic when the comparison contradicts itself. More often it says
nothing and returns a list that is not sorted.

```rust
v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal)); // NaN "equals" everything: no order
v.sort_by(f64::total_cmp);                                     // one order, NaN included
let mut keyed: Vec<_> = v.into_iter().map(|s| (s.score_now(), s)).collect();   // each key computed once
keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
```

* **Do not sort by `to_bits()`.** It put -1.0 and -5.0 after 3.0.
* **Sort floats with `total_cmp`**, or refuse NaN when the value comes in and wrap it in a type that
  implements `Ord`.
* **Never read a clock, a counter or a lock inside a comparison.** hickory computed a decaying score there,
  and one server had two scores in one sort. Compute the keys first.
* **Derive `Ord`.** If you write it, compare the same fields in the same sequence on every path, with
  `a.x.cmp(&b.x).then_with(|| ...)`.
* **Let `PartialOrd` call `Ord`, and keep `Eq` in agreement.** A `BTreeMap` or a `BinaryHeap` with a
  contradictory order loses items without a panic.
* **Different kinds of value need a rank first.** nushell compared two records by their common columns, and
  three records could go round in a circle.
* **Test it with `proptest`**: for any three values, `a <= b` and `b <= c` must give `a <= c`.

Failure-mode check: **are there three values for which this says a < b, b < c and c < a, or "equal" twice
and "less" once?**

Rust and not only Rust: Java's sort throws "Comparison method violates its general contract!" for the same
reason. The type that keeps NaN out is `[R:parse-dont-validate]`.

## Keep a path, an argument and a variable from the system as OsStr [R:a-path-is-not-a-string]

> Partly held by lint:clippy::disallowed_methods[R:a-path-is-not-a-string] + pack-detector:ast-grep[display-as-a-path] where the controls pack is installed; a path put into a longer `format!` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits fd 6c9e743; uv f385b7aa2; cargo 87fdf7660; rustup 7fac19df, ae1ca03c; qdrant 1abe3927e; helix 23907a06; nushell 3fa2e1679; vector 2485565b3; starship 5ee09aa4 -- read 2026-12-23.

The system promises bytes on Unix and 16-bit units on Windows. It does not promise text.

```rust
for (key, value) in std::env::vars() { }       // panics if ANY variable is not Unicode
for (key, value) in std::env::vars_os() { }    // gives them all

cmd.arg(path);                                 // takes any AsRef<OsStr>: no conversion
cmd.arg(path.to_str().unwrap());               // panics for one user in ten thousand
```

Run on Rust 1.96 on Windows. Two different names that are not Unicode became the same text under
`to_string_lossy`. A path built from it opens another file, or none.

* **Take `&Path`, and pass `&Path` on.** `Command::arg`, `fs` and a `PathBuf` argument in `clap` need no
  `String`.
* **Use `args_os`, `vars_os` and `var_os`.** `env::args()` panics on such an argument as well.
* **Use `path.display()` only for people.** Never parse it, hash it, or use it as a key.
* **Where text is really needed, such as JSON, return an error that names the path** with `{path:?}`, or use an
  encoding that can be reversed.
* **For output that another program reads, write the bytes**, with a zero byte between names.
* **Skip the bad entry and not the whole list.** nushell first dropped all of `PATH` for one bad folder, and
  then could not find `cmd.exe`.
* **Forbid the short forms** in `clippy.toml` with `disallowed-methods`: `Path::to_str`,
  `Path::to_string_lossy`, `env::args`, `env::vars`.
* **Test with one bad name**: `OsStr::from_bytes(b"a\xff")` on Unix, `OsString::from_wide(&[0x61, 0xD800])` on
  Windows.

Failure-mode check, for each path that becomes text: **who reads it, a person or a program?**

## End a RefCell borrow before you call anything that can come back [R:a-refcell-borrow-ends-before-other-code-runs]

> Partly held by lint:clippy::disallowed_types[std::cell::RefCell] where the controls pack is installed; a `RefCell` that a dependency hands out is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits zed 78f5d7446, a658e1d3b; bevy cc4398e17; deno 20a89d46c; actix-web f6ff056b; wezterm 900bab10; cargo 3f2ece7a9, 628ae1d7e; meilisearch 0a21d9bfb -- read 2026-12-23.

```rust
for f in cell.borrow().iter() { f(&cell); }          // f calls cell.borrow_mut(): panic

let handlers = cell.borrow().clone();                 // copied out, and the borrow has ended
for f in &handlers { f(&cell); }
```

The hidden form is a temporary. On Rust 1.96 this panicked, because the borrow in the head of a `match` lives
to the end of the last arm:

```rust
match cell.borrow_mut().take() { Some(_) => { cell.borrow_mut().replace(2); } None => {} }

let taken = cell.borrow_mut().take();                 // the borrow ends at this semicolon
if taken.is_some() { cell.borrow_mut().replace(2); }
```

* **Take the value out, end the borrow, then act.** `take()`, `replace()` and a clone of an `Rc` are short.
* **Use a `Cell` for small `Copy` values.** It never lends anything, so it cannot panic.
* **Count the operating system as a caller.** Showing a window or moving the focus can run your handler
  before the call returns.
* **Hide the cell in a type whose methods return values**, never a `Ref`, and never run a caller's closure.
* **`clippy::await_holding_refcell_ref` is on by default** and finds the `.await` case only.
  `clippy::significant_drop_in_scrutinee` reports the `match` form for a `Mutex` and not for a `RefCell`, and
  `clippy::single_match` offers an `if let` that panics as well. To cover the rest, ban
  `std::cell::RefCell` under `disallowed-types` in `clippy.toml`, and allow it in the one type that hides it.
* **`try_borrow_mut` does not repair this.** It turns the panic into a lost update, unless you put the work in
  a queue.

Failure-mode check, for each `borrow`: **which code that I did not write runs before it ends?**

With threads the same shape is a deadlock and not a panic: `[R:a-lock-is-hidden-behind-sync-methods]`.

## Cut a string where a character ends, never at a byte you counted [R:a-string-is-cut-at-a-char-boundary]

> Partly held by lint:clippy::string_slice + lint:clippy::disallowed_methods[R:a-string-is-cut-at-a-char-boundary] where the controls pack is installed; a cut between characters that a reader sees as one is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nushell 4c8bc5868, d52c66f0a; influxdb 92133efbc; cargo 016f414a5; qdrant e941be438, ce468c04f; vector ef57b2316; uv 4861b285b; polars 8b8dc1e82 -- and in Go alertmanager f0f37b91 -- read 2026-12-23.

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

## Return an ExitCode from main: process::exit runs no destructor [R:an-exit-runs-no-destructor]

> Partly held by lint:clippy::exit + lint:clippy::disallowed_methods[R:an-exit-runs-no-destructor] + type:held::output::Exit where the controls pack is installed; an exit inside a library that the list does not name is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tikv 074310981; delta 35ba0dc; sccache f40e872 -- read 2026-12-23.

```rust
let mut w = BufWriter::new(File::create("out.txt")?);
w.write_all(b"hello")?;
std::process::exit(3);              // out.txt has 0 bytes

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); ExitCode::from(2) }
    }
}
```

The empty file was made on Rust 1.96.

* **Return from `main`.** By then everything in `run` has been dropped. `ExitCode::from(2)` carries any status
  up to 255.
* **Give the exit code a type**: an enum with one variant for each status, which `main` converts. Functions
  return it or an error, and none of them ends the process.
* **Look for exits in libraries.** clap's `parse()` and `Error::exit()` end the process. Call `try_parse()`,
  print the error, and return its `exit_code()`. sccache lost a profile through `--version`.
* **With tokio, a blocked thread holds up the return.** After a read of `tokio::io::stdin()` was given up,
  `main` returned only when the input closed, 4 s later. Drop your own values, then call
  `Runtime::shutdown_background`.
* **If an early exit cannot be avoided, flush first**: standard output, the log writer, and any guard of
  `tracing_appender`.
* **Forbid it with `clippy::exit`**, which is off by default. It allows the call in `main` itself.
* **A destructor is not a promise in any case.** A killed process runs none, so what must be on the disk is
  flushed and synced where it is written.

Failure-mode check, for each `exit`: **what is alive in the callers, and what does its `Drop` do?**

The Go form is `[R:a-fatal-log-runs-no-defer]`. With `panic = "abort"`, a panic skips every `Drop` too.

## Collect into a Result: flat_map, flatten, filter_map with ok and while let Ok all throw the errors away [R:an-iterator-drops-the-errors-it-is-told-to-skip]

> Partly held by pack-detector:ast-grep[lost-error] + lint:clippy::disallowed_methods[std::iter::Iterator::flat_map] + type:held::results::NoLostErrors where the controls pack is installed; an ok() in a called function, a flatten() on a variable in a file without the guard, and an if let Ok with no else is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits zebra f2ec7e5; datafusion b09205af; nushell f9c465236; qdrant d73f359db; deno 49a1c401e -- read 2026-12-23.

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

## Subtract unsigned numbers with a method that says what happens below zero [R:an-unsigned-subtraction-checks-first]

> Partly held by lint:clippy::arithmetic_side_effects + lint:clippy::unchecked_time_subtraction + lint:clippy::disallowed_methods[std::ops::Sub::sub,std::ops::SubAssign::sub_assign] where the controls pack is installed; a `saturating_sub` that hides a wrong count is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits diesel 3b235e08; helix 28780c87, 10f07d7e; bat 26899e3; axum 816407a; quinn b699e5c8, ec7987f8; tokio ebf61b45; sqlx 5d3787ef; zed e052127e1; nushell 31a60c7cd; h2 0189722; polars 219ba8ff7; vector bd9b87700; nextest 5721906b; rust-libp2p a753ab0a -- read 2026-12-23.

```rust
let left = width - used;                   // debug: panic; release: 18446744073709551612
let left = width.saturating_sub(used);     // nothing left is a normal case
let start = len.checked_sub(suffix).ok_or(Error::Range { len, suffix })?;   // it is an error
```

The first line was run on Rust 1.96 with 1 and 5. The debug build stopped with `attempt to subtract with
overflow`, and the release build printed the number above.

* **Choose by meaning.** `saturating_sub` where zero is the right answer, `checked_sub` where it is an error,
  `abs_diff` for a distance.
* **Look first at the empty case**: `len - 1`, `rows - 1`, `index - 1` on the first line. Use `last()`,
  `split_last()` or `checked_sub(1)`.
* **Do not hide a wrong count.** If a counter must never go below zero, `saturating_sub` covers the bug. Find
  the second decrement, or the one that came too early.
* **`Instant - Duration` panics**, in release as well. Use `checked_sub`.
* **Set `overflow-checks = true` under `[profile.release]`** unless a measurement says no. A panic with a line
  number is better than a wrong number.
* **Turn on `clippy::arithmetic_side_effects` and `clippy::unchecked_time_subtraction`.** Both are off by
  default. The first reports bare `-` and `+` everywhere, so begin with the crates that read outside data.
* **Give a width or a balance its own type** without `Sub`, and one method, `left_after`. A bare `-` then does
  not compile (E0369).

Failure-mode check, for each minus: **what if the right side is larger by one?**

The other end, where a signed number has no positive form, is `[R:the-lowest-integer-has-no-positive]`.
For input from outside, see `[R:bytes-from-outside-never-reach-a-panic]`. Go wraps with no panic in any build:
`[R:an-integer-conversion-wraps-silently]`.

## Take the size of a signed number with unsigned_abs or checked_abs, because the lowest one has no positive form [R:the-lowest-integer-has-no-positive]

> Partly held by lint:clippy::arithmetic_side_effects + lint:clippy::disallowed_methods[R:the-lowest-integer-has-no-positive] where the controls pack is installed; a division by the constant -1, and an abs inside a crate is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits typst 2df6f94; jiff a8bbd6c; time afceadc; influxdb 6f07b3f54; pgx 25eeda2; go af824cc606 -- read 2026-12-23.

`i64` goes from -9223372036854775808 to 9223372036854775807. The first has no partner.

| `i64::MIN` | debug | release |
|---|---|---|
| `.abs()` | panic | -9223372036854775808 |
| `-m` | panic | -9223372036854775808 |
| `m / -1` | panic | panic |

```rust
let size: u64 = m.unsigned_abs();                    // 9223372036854775808, always right
let m = m.checked_abs().ok_or(Error::TooLarge)?;     // it stays signed, and may not fit
```

Run on Rust 1.96 with the default profiles.

* **Use `unsigned_abs` when only the size matters**: a distance, a number to print, a sum.
* **Use `checked_abs`, `checked_neg`, `checked_div` and `checked_rem`** when the value stays signed and comes
  from outside.
* **Division by -1 is the second way to fail**, after division by zero. Test for both, or use `checked_div`.
* **Do not rely on the panic.** It is there only with `overflow-checks`, which release builds leave off. jiff's
  documentation promised a panic that came only in debug builds.
* **Format a number by its size and its sign apart.** pgx printed `--2562047788`.
* **Put `MIN`, `-1`, `0` and `MAX` in every test of a function on signed integers.** Name them also in a
  property test: a random `i64` is almost never `MIN`.

Failure-mode check: **what does this give for `i64::MIN`, in the release build?**

In Go `-m`, `m / -1` and a hand-written `abs` give back the negative number and never panic. The other end of
the range is `[R:an-unsigned-subtraction-checks-first]`.

## Add an extension with with_added_extension or format!, because with_extension replaces what follows the last dot [R:with-extension-cuts-at-the-last-dot]

> Partly held by lint:clippy::disallowed_methods[std::path::Path::with_extension,std::path::PathBuf::set_extension] where the controls pack is installed; file_stem and extension, which cut a version at the same dot is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits pixi c3aec7e; deno 366b2f1ed; tauri b52da29; rust f7c51a2d2f -- read 2026-12-23.

```rust
Path::new("my-app-2.9.2").with_extension("so");          // my-app-2.9.so
Path::new("my-app-2.9.2").with_added_extension("so");    // my-app-2.9.2.so
dir.join(format!("{name}.so"));                          // my-app-2.9.2.so
```

Run on Rust 1.96. `foo-1.2.1` and `foo-1.2.2` both become `foo-1.2.json`, so one cache entry overwrites the
other.

* **Use `with_extension` only to exchange an extension** that you know is there, such as `.rs` for `.d`.
* **To add one, use `with_added_extension`** (Rust 1.91),
  or build the name with `format!` before it becomes a path.
* **Expect dots in names that people or packages choose**: versions, domains, `my.package`, hashes with a
  suffix.
* **The same holds for `file_stem` and `extension`.** The stem of `a.tar.gz` is `a.tar`, and the "extension" of
  `my-app-2.9.2` is `2`.
* **Put a name with a version in the test**, and test that two versions give two paths.

Failure-mode check: **what does this return for the name `app-1.2`?**

Go's `filepath.Ext` cuts at the last dot too.

<!-- relearn:generated v0.8.1 sha256=1bc3444d8afc6d344b5d537d51a9782c1fad1f3f25a20a8f30ffca181371ddbe rules=R:a-canonical-path-is-for-comparing,R:a-closed-pipe-is-a-normal-end,R:a-comparator-is-a-total-order,R:a-path-is-not-a-string,R:a-refcell-borrow-ends-before-other-code-runs,R:a-string-is-cut-at-a-char-boundary,R:an-exit-runs-no-destructor,R:an-iterator-drops-the-errors-it-is-told-to-skip,R:an-unsigned-subtraction-checks-first,R:the-lowest-integer-has-no-positive,R:with-extension-cuts-at-the-last-dot -- DO NOT EDIT; regenerate with `relearn build` -->
