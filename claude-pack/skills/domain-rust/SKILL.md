---
name: domain-rust
description: "Engineering discipline for working in rust. Covers: design types first; a canonical path is for comparing; a closed pipe is a normal end; a comparator is a total order; a macro names its paths in full; a path is not a string; a refcell borrow ends before other code runs; a rust file holds more than rust; a string is cut at a char boundary; an unsigned subtraction checks first; borrow in signatures; bytes from outside never reach a panic; each feature builds alone; module visibility is deliberate; must use on consequential returns; newtype liberally; parse wide then range check; seal closed trait sets; typestate builder for required fields; typestate for protocols; verify the abstraction compiled away; async all the way; errors name what failed; justify every clone; no let underscore on a local; parse dont validate; private fields only; xplat fixtures; no anyhow in libraries; no unwrap in production"
---

# domain: rust rules

## Do not canonicalize a path that you will show, store or hand on [R:a-canonical-path-is-for-comparing]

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

## Write every path in a macro so that it holds in a stranger's file [R:a-macro-names-its-paths-in-full]

> Written down from Commits serde b60e4092, 1e36ef55; sea-orm cbbd63e5, 13d383e4; indexmap c067355; bevy 4b525ebb6; tokio b4c3246d, 97d06ae1; polars 4c0d857a5; rust-libp2p 93ff335c; clap 6dc8353f; wasmtime 8da3de675 -- read 2026-12-23.

Local variables in `macro_rules!` are kept apart from the caller's. Names of types, functions, traits and
crates are not: they mean whatever they mean in the caller's file.

```rust
#[doc(hidden)] pub mod __private { pub use futures_core; }   // the caller need not depend on it

#[macro_export]
macro_rules! first_ready {
    ($stream:expr) => {{
        fn assert_stream<S: $crate::__private::futures_core::Stream>(_: &S) {}
        let stream = $stream;
        assert_stream(&stream);
        ::core::result::Result::Ok::<_, $crate::Error>(stream)
    }};
}
```

Three short forms failed in another crate on Rust 1.96: `Ok` (E0107, the caller had an enum with that
variant), `futures_core::Stream` (E0433) and a bare `helper()` (E0425).

* **Start each path with `$crate::` or `::core::`.** `crate::` is a mistake that `clippy::crate_in_macro_def`
  reports.
* **Reach a dependency through your own crate**, by a hidden `pub use`. The caller may not have it, or may have
  another version.
* **Call trait methods as functions**: `::core::clone::Clone::clone(&x)`. The caller may not have the trait in
  scope, or may have a method of that name.
* **In a derive macro every name can collide.** Use `Span::mixed_site()`, or names such as `__field0`, for your
  variables. A field of the user's struct can have any name.
* **Keep one test file that is hostile**: `#![no_implicit_prelude]`, an enum called `Result`, an empty
  `mod std`. Compile it with `trybuild` as a case that must pass.

Failure-mode check, for each name in the output: **if the caller's file has something else with this name,
which one is used?**

## Keep a path, an argument and a variable from the system as OsStr [R:a-path-is-not-a-string]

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
  `clippy::single_match` offers an `if let` that panics as well. No lint covers the rest.
* **`try_borrow_mut` does not repair this.** It turns the panic into a lost update, unless you put the work in
  a queue.

Failure-mode check, for each `borrow`: **which code that I did not write runs before it ends?**

With threads the same shape is a deadlock and not a panic: `[R:a-lock-is-hidden-behind-sync-methods]`.

## Before editing SQL, an HTTP handler or unsafe code in a Rust file, open the rule set for it [R:a-rust-file-holds-more-than-rust]

Rule sets load by file name, and a `.rs` file loads the ones for Rust. What is inside the file can belong
to another subject, and nothing announces that its rules were not loaded.

| The Rust file has | Open |
|---|---|
| SQL in a string, `sqlx::query!`, `rusqlite` | `domain-sql` |
| a route, a handler, an extractor, a middleware | `domain-http-api` |
| `unsafe`, `extern`, a raw pointer, `windows-sys` or `libc` | `domain-unsafe-rust` |
| tokens, sessions, passkeys, permissions | `domain-iam` |
| a hot path with a latency bound | `domain-low-latency` |
| HTML or CSS, in a template or a string | `domain-html` |
| `aya`, `aya_ebpf`, a BPF map, a probe or a loader | `domain-ebpf` |
| `kernel::`, `module!`, a Rust-for-Linux module | `domain-kernel-module` |

* **Open it before the first edit**, not after the review. If a set is not installed, say so and go on.
* **Only the ones that the change touches.** Loading all of them costs attention that the task needs.
* **In a new project, name the chosen sets in its `CLAUDE.md`**, so that each session opens them without
  having to notice.
* **Better: move the subject into its own file.** `include_str!("orders.sql")` and
  `sqlx::query_file!` put SQL where its rules load by themselves, and where its own tools can check it.

Failure-mode check, for each Rust file about to change: **which language or protocol other than Rust is
written in it?**

## Cut a string where a character ends, never at a byte you counted [R:a-string-is-cut-at-a-char-boundary]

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

## Subtract unsigned numbers with a method that says what happens below zero [R:an-unsigned-subtraction-checks-first]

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

For input from outside, see `[R:bytes-from-outside-never-reach-a-panic]`. Go wraps with no panic in any build:
`[R:an-integer-conversion-wraps-silently]`.

## Async is async all the way down [R:async-all-the-way]

> Partly enforced by hook:no-block-on-in-async; every other way a runtime thread is blocked inside async -- synchronous file and network I/O, a std::sync lock held across an await, a long CPU section never handed to spawn_blocking -- and any Rust file outside a `src/` tree is held by this instruction alone.

An async runtime multiplexes many tasks onto few threads. A blocking call does not delay one task.
It removes a worker from the pool for its duration, and delays every task that would have run
there. The victims are unrelated to the code that blocked. The symptom is unexplained tail
latency somewhere else entirely, and it is close to unattributable after the fact.

```rust
let v = rt.block_on(fetch());  // inside async code: the worker thread stops
let v = fetch().await;         // the worker runs other tasks meanwhile

// in a synchronous main, where sync code enters async:
rt.block_on(async_main()) // allow:block-on
```

* **Await the future; never call `block_on` inside async code.** `block_on` is correct only at
  the boundary where synchronous code enters async: `main`, a test, a callback from a C library.
  Mark top-of-stack glue that builds a runtime in a sync `main` on its line, with
  `// allow:block-on`.
* **Once inside async, stay inside.** Use async I/O, not a synchronous file or socket read.
* **Use an async-aware lock wherever a guard must survive an `await`.** A `std::sync::Mutex`
  guard held across an `await` is the same mistake. `clippy::await_holding_lock` reports it by default,
  and `tokio::spawn` refuses the future, because the guard is not `Send`. It holds a
  lock while the task is descheduled. The contending task then blocks its own worker thread, and
  the failure presents as a deadlock rather than as a lock.
* **Move work that genuinely blocks to `spawn_blocking`, and await its handle.** CPU-bound compute
  and a synchronous third-party client are such work.

Tokio's own `block_on` panics inside a task: "Cannot start a runtime from within a runtime". That is the
honest failure. `futures::executor::block_on` has no such check. It stops the worker, and when no other
worker is free to run what it waits for, it waits for ever. So one with many threads hides the mistake
until load removes the hiding place.

Failure-mode check: **between two awaits in this async code, what can block the thread it runs
on?**

## Take a borrow in the signature unless the function needs to own [R:borrow-in-signatures]

A signature is a statement about what the function needs. An owned parameter says "I will keep
this". When the body only reads, the signature is untrue, and every caller pays for it in an
allocation. With clippy's `needless_pass_by_value` on (it is in `clippy::pedantic`), Rust 1.99.1
says so:

```rust
pub fn greet(name: String) -> usize { name.len() }
// warning: this argument is passed by value, but not consumed in the
//          function body
//   help: consider changing the type to: `&str`
```

* **Take `&str` over `String`, `&[T]` over `Vec<T>`, `&Path` over `PathBuf`.** The borrow says
  what the body does: it reads.
* **Own the parameter exactly where the function stores it.** There, `impl Into<String>` is the
  courteous form. A caller holding a `String` moves it in for nothing. A caller holding a `&str`
  allocates once, knowingly.
* **Return `&str` rather than `&String`.** The extra indirection buys the caller nothing. It pins
  the field's representation into the public API.
* **Borrow at the first signature, before callers copy it.** The cost is rarely the single
  allocation. An owned parameter propagates: the caller clones to satisfy it, and its caller
  clones to satisfy that. A signature chosen without thought becomes a column of clones that each
  look locally necessary.

Failure-mode check: **does the body keep this parameter, or only read it?**

`[R:justify-every-clone]` is where those clones surface; this rule is how they are never created.

## Data from outside the process is decoded only with calls that return an error [R:bytes-from-outside-never-reach-a-panic]

> Written down from Commits sqlx 4161768c, 88dbe513, f574e07d; quinn 655a8ad0; vector 26be0f103; uv db0000929 -- read 2026-12-23.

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

## Design by writing the types first, before any logic [R:design-types-first]

> Has recurred 2 time(s) since it was written; most recently 2026-11-01.

Sketch the types until the design falls out, then write the logic. When the types are right, much
of the implementation writes itself, and many wrong implementations stop compiling.

* **Write the types before any function body or test.** The type-level sketch is the executable
  specification a test-first red phase is reaching for, and the stronger one. A test samples
  points of the behaviour space. A type constrains the whole space, and the compiler proves it
  everywhere, at compile time, for as long as the code exists.
* **In Rust, let this ordering supersede any test-first default.** Tests are not removed. They
  move down to the layer where they are the right tool.
* **Use property tests for behavioural laws the types cannot encode**, and unit tests as
  regression pins for past bugs.
* **Apply each guarantee at the strongest layer that can hold it.**

Failure-mode check: **which of these guarantees could move up a layer?** When reviewing, ask this
first, before "does it pass".

## Build each crate and each feature on its own in the gate [R:each-feature-builds-alone]

> Written down from Commits diesel 43fb47bb; sea-orm 68cad629; swc b70c5f8ade; rustup 41e26d9e; quinn 48ed425d, f28cb3d8; nushell 9d3157963; polars b807825c5; tokio 52cd2400; ruff 28b5a868d; rustls 37cf551f, 121d813c; wasmtime bc06450a0; reqwest 0bfa526; serde 99bc52f6 -- read 2026-12-23.

Cargo builds each dependency once, with every feature that anyone in the build asked for.

```toml
# a/Cargo.toml: uses tokio::net::TcpListener, and forgot "net"
tokio = { version = "1", features = ["time"] }
# b/Cargo.toml, in the same workspace
tokio = { version = "1", features = ["net", "io-util"] }
```

```console
$ cargo check --workspace          # passes: b switched "net" on for a
$ cargo check -p a                 # error[E0425]: cannot find type `TcpListener` in module `tokio::net`
$ cargo hack check --each-feature --no-dev-deps --keep-going
```

Run on Rust 1.96. The last command found this crate, and also a feature in `b` that did not compile.

* **Run `cargo hack check --each-feature --no-dev-deps` in the gate.** It checks each crate alone, with no
  features, and with each one by itself. `--no-dev-deps` matters: a test dependency switches features on too.
* **Use `--feature-powerset --depth 2`** where features touch each other. It costs much more time.
* **A feature only adds.** Someone else can switch it on for you, so two features that exclude each other
  will meet. Use a function, a type or a `cfg` for a choice.
* **Put the `cfg` on a module and not on ten items.** Then nothing outside it can use half of it.
* **Make `unexpected_cfgs` an error.** The compiler then reports `feature = "exrta"`, which would otherwise be
  code that is never built.

Failure-mode check: **does this crate still build for someone who has only it, with the default features off?**

## Error enums carry the values that identify the failure [R:errors-name-what-failed]

> Partly enforced by hook:no-string-error; field-less variants, variants omitting the identifying value, and a catch-all named Unknown(String), which a line cannot tell from a variant carrying the unrecognised value is held by this instruction alone.

Every distinct failure is a variant of a `thiserror` enum, and every variant carries the values
that identify the instance:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("TCP connect to {addr} failed")]
    Tcp { addr: SocketAddr, #[source] source: io::Error },
    #[error("timed out after {elapsed:?}")]
    Timeout { elapsed: Duration },
}
```

* **Make each distinct failure a variant of a `thiserror` enum.** The caller can then `match`:
  retry a `Timeout`, surface a `Tcp`. A string leaves it parsing prose that changes the next time
  someone edits a message.
* **Make every variant carry the values that identify the instance.** Such a value may be a path,
  an address, a key or an elapsed time. The message then names the actual address. One log line is enough to act on, rather than the start of an investigation.
* **Keep the cause in `#[source]`, not interpolated into the text.** The chain then prints once,
  at the edge. No layer restates the layer beneath it.
* **Give one variant to each condition a caller could plausibly treat differently.** Collapsing
  four causes into `Other(String)` re-creates the string error inside an enum. It reads as a type
  and behaves as prose, and it is the shape this rule exists to catch.

Failure-mode check: **can a caller match on this failure, and does its message name the
instance?**

## Every clone() carries its reason, or the design is wrong [R:justify-every-clone]

> Partly enforced by hook:no-clone-without-comment; whether the comment states a real reason rather than restating the call, and any Rust file outside a `src/` tree is held by this instruction alone.

A borrow-checker error is a question about ownership. `clone()` does not answer it: it pays to
avoid answering it. Where a clone survives examination, its reason sits beside it, in the house
form used throughout this codebase:

```rust
let sources: Vec<RuleTag> = rules.iter().map(|r| r.tag().clone()).collect(); // allow:clone: the OutputFile owns its provenance, outliving the &Library borrow
```

* **Try the answers before the clone.** Restructure so one owner is obvious. Take a borrow with a
  named lifetime. Split the borrow across smaller fields. Share with `Arc` or `Rc` where the value
  is genuinely shared rather than copied.
* **Write the reason beside every clone that survives.** The comment is what makes the rule
  reviewable. Unannotated clones are indistinguishable from one another. A reviewer must then
  re-derive the ownership argument for every one, and in practice re-derives it for none.
* **State a claim that can be checked.** An annotated clone can be checked, found, and removed
  the day the design around it changes.
* **Give a reason about ownership or lifetime.** "To make it compile" is the error class restated,
  not a justification. Two copies of a value the code believes is one value are a correctness bug.
  It waits for whoever mutates the wrong one.
* **Fix the signature before annotating the call site.** Most clones that survive review were
  created by a signature, not by a call site. Fixing the parameter usually deletes the clone
  rather than annotating it.

Failure-mode check: **what does this clone say about ownership that a borrow could not?**

`[R:borrow-in-signatures]` is where the pressure to clone comes from.

## Modules are the encapsulation boundary; pub is a deliberate export [R:module-visibility-is-deliberate]

Visibility is the statement of what may still be changed freely. It is the only such statement a
compiler can check, so it is not paperwork.

```rust
pub use store::Registry; // the crate root: the public API is a list someone wrote

mod store {
    pub struct Registry { entries: Vec<String> }
    pub(crate) fn reset(r: &mut Registry) { r.entries.clear(); } // crate-wide
    fn add(r: &mut Registry, entry: String) { r.entries.push(entry); } // after a check
}
```

* **Use `pub(crate)` and `pub(super)` freely, and keep bare `pub` for what the crate deliberately
  exports.** The default matters because `pub` is cheap to add and expensive to remove.
* **Make an item public only as a decision.** Once it is public, an external caller may depend on
  it. The module can no longer be reorganised, and the field can no longer be renamed. The helper
  written for one call site is now a supported API. None of that was decided; it was defaulted
  into.
* **Keep a helper that may only be called after a check beside that check, private to the
  module.** A module holds an invariant the same way a type does. "Only after" is then enforced,
  because nobody elsewhere can call the helper at all. Making it public turns that guarantee into
  a doc comment.
* **Re-export the intended surface explicitly at the crate root with `pub use`.** Make everything
  behind it as private as it can be. The public API is then a list someone wrote, not the residue
  of where the code happened to live.

Failure-mode check: **if this item is renamed tomorrow, whose code breaks, and did anyone choose
that?**

`[R:private-fields-only]` makes the same argument one level down, at the field rather than the
item. The two are separable: a private field on a `pub` type leaks structure, and a `pub(crate)`
type with public fields leaks none. Satisfying either says nothing about the other.

## Mark consequential return values #[must_use] [R:must-use-on-consequential-returns]

Mark a return that carries the outcome, and the compiler flags a discarded one at every call
site, present and future. Without the mark, a reviewer must notice one bare statement among a
hundred. Under `cargo clippy` on Rust 1.99.1, both bare calls below warn:

```rust
#[must_use]
pub struct Receipt;

pub fn charge() -> Receipt { Receipt }

#[must_use = "the write may have failed"]
pub fn save() -> Result<(), std::io::Error> { Ok(()) }

pub fn caller() {
    charge(); // warning: unused `Receipt` that must be used
    save();   // note: the write may have failed
}
```

* **Give every function that returns a `Result` a
  `#[must_use = "<what is lost if this is dropped>"]`.** On a `Result` the reason is the
  attribute's whole content. `Result` is already `#[must_use]`, so a bare attribute there adds
  nothing, and clippy's `double_must_use` refuses it.
* **Put `#[must_use]` on every other function whose return value is the point of calling it.**
  A status or a freshly minted witness is such a value.
* **Prefer the attribute on the type to the attribute on the function.** `#[must_use] struct
  Receipt;` travels to every function that returns a `Receipt`. That includes the ones written
  later by someone who never read this rule. The function-level attribute must be remembered each
  time.
* **Attach it to the type whenever the type is always consequential.** Fall back to the function
  only for the narrower case, where the same type is sometimes worth discarding.
* **Escalate the resulting warning to an error in CI.** A `#[must_use]` whose violation prints a
  note nobody reads is a comment with extra syntax. The guarantee it claims is then held nowhere.

Failure-mode check: **if a caller drops this return value, does the build fail?**

## Newtype liberally: distinct concepts get distinct types [R:newtype-liberally]

Every domain concept gets its own type, even when the underlying representation is identical.

```rust
struct Miles(f64);
struct Kilometers(f64);
fn trip(distance: Miles) {}

trip(Kilometers(5.0)); // error[E0308]: mismatched types (rustc 1.99.1)
```

* **Wrap each concept in its own type.** Write `Miles(f64)` and `Kilometers(f64)`, `Host(String)`
  and `Port(u16)`. Never pass two bare `f64`s, or a `String` and a `u16` whose order only a human
  remembers.
* **Carry the newtype everywhere after the boundary mints it.** Do not unwrap it back to the
  primitive.
* **Expect no runtime cost, and check that where the cost is load-bearing.** Newtypes are
  ordinarily zero-cost: they compile to the same machine code as the primitive. The only thing
  they add is the compile error you want. Where that cost is load-bearing,
  `[R:verify-the-abstraction-compiled-away]` requires the claim to be checked rather than
  repeated.
* **Make the mix-up unwritable.** The unit mix-up that cannot be written is cheaper than the one
  caught in review, and far cheaper than the one that is not.

Failure-mode check: **if two arguments of this function are swapped, does the call still compile?**

`[R:parse-dont-validate]` is where the newtype comes from: the boundary mints it as a witness.
This rule is about carrying it everywhere afterwards.

## No anyhow in library return types [R:no-anyhow-in-libraries]

> Also enforced by hook:no-anyhow-in-lib.

This rule has graduated: the no-anyhow-in-lib hook enforces it deterministically, at write time.

```rust
use anyhow::Result;     // in src/lib.rs: the hook blocks it
use thiserror::Error;   // an enum with a variant per failure
```

* **Return a typed error enum from a library crate**, built with thiserror. The Result then
  says exactly what can go wrong, and a caller can match on it.
* **Keep anyhow at the outermost binary edge**, such as a binary's `main.rs`. That is the only
  place it belongs.

Failure-mode check: **can a caller of this library match on each way a call fails?**

## Do not silence an unused local with let _ =; use it, report it, or delete it [R:no-let-underscore-on-a-local]

> Partly enforced by hook:no-let-underscore-local; underscore-prefixed bindings is held by this instruction alone.

The compiler's unused-binding warning is a reader. It says that a value you went to the trouble
of computing reaches nothing. `let _ = x;` exists to switch that reader off. On a local, it almost
always switches the reader off at the moment the warning was right.

```rust
let _ = mode;                                 // two cases now run as one
if let Err(e) = op() { let _ = e; continue; } // the failure leaves no event

match mode { Mode::A => a(), Mode::B => b() }               // the branch
if let Err(e) = op() { warn!("op: {e}"); continue; }        // a named event
```

The mistake takes two shapes:

* **A distinction computed and dropped.** A flag is parsed, a mode is decoded or a config value
  is read, and then discarded. The cases it was meant to separate are silently handled as one.
* **A failure caught and dropped.** The second line of the example leaves no event anywhere. The failure happened, and nothing in the system can say so afterwards.

Both shapes compile clean under `-D warnings`. To a reviewer, both read as a decision someone made.
When the warning fires, do one of the first three things below. The fourth is for a binding that
is dead by design.

* **Use the value.** An unused distinction usually means a branch is missing, and the warning is
  pointing at it.
* **Report or propagate it.** An error that is genuinely safe to ignore still gets a named event,
  or a comment saying why nobody downstream needs to know.
* **Delete the code that computed it.**
* **Where a binding is dead by design, rewrite the code so the dead assignment never happens.**
  The last assignment to a loop variable is one such binding. Rewrite the loop; do not mute the
  warning over it.

Failure-mode check, whenever you are about to write `let _ = name;`: **what was this value
computed to decide, and where does that decision now happen?** If the answer is "nowhere", the
warning was right.

* `[R:must-use-on-consequential-returns]` governs `let _ = f();` on a call, which discards a
  return value. This rule is about a local you already hold.
* `[R:guarantee-needs-a-reader]` relies on the compiler to catch unread bindings. `let _ =` is the
  one spelling it does not warn about. `clippy::let_underscore_untyped` (off by default) does.

## No unwrap() in production code [R:no-unwrap-in-production]

> Also enforced by hook:no-unwrap-in-src + hook:no-expect-empty-msg.

This rule has graduated: the no-unwrap-in-src hook enforces it deterministically at write time,
so the instruction layer no longer has to.

```rust
let x = f().unwrap();                            // blocked: no context
let x = f().expect("ok");                        // blocked: names nothing
let x = f().expect("config parsed at startup");  // names what should have held
let x = f()?;                                    // the caller decides
```

* **In production code, return the error with `?` in place of unwrap().** Let the caller decide
  how to surface it.
* **Use expect() only with a meaningful panic message**, one that names the resource and the
  invariant.

Failure-mode check: **if this panics, does its one log line say what failed and which invariant
broke?**

## Parse, don't validate [R:parse-dont-validate]

> Partly enforced by hook:no-free-validator; re-checking parsed data at interior call sites is held by this instruction alone.

```rust
pub fn validate_host(s: &str) -> bool {            // drops the proof
pub fn parse(s: &str) -> Result<Host, HostError> { // a Host is the proof
```

* **Transform raw input into a rich domain type at the outermost boundary.** The result is a
  witness newtype, and its existence proves the check happened.
* **Take the witness in interior code, and never re-check it.** One perimeter holds one check,
  and the compiler enforces it everywhere after.

Failure-mode check: **does any interior function check again what a type from the boundary
already proves?**

`[R:parse-wide-then-range-check]` sharpens this: the boundary must be able to see the illegal
value in order to name it.

## Parse wide, then range-check [R:parse-wide-then-range-check]

Run on rustc 1.99.1:

```rust
let port: u16 = s.parse().map_err(|_| E::NotANumber)?;  // "70000", "-1": NotANumber
if port == 0 { return Err(E::OutOfRange); }             // OutOfRange: only "0"

let wide: i64 = s.parse().map_err(|_| E::NotANumber)?;  // "70000" and "-1" fit
u16::try_from(wide).ok().filter(|&p| p != 0).map(Port).ok_or(E::OutOfRange)
                                                        // "70000", "-1": OutOfRange
```

* **Parse into a type wide enough to represent the out-of-range value.** The perimeter must be
  able to see the illegal value in order to name it illegal.
* **Then range-check, to mint the narrow newtype.** Parsing straight into the target type
  collapses "out of range" into "not a number". The OutOfRange variant becomes a lie, and the
  compiler does not catch it.

Failure-mode check: **can a value just past the range reach the out-of-range variant?**

## Struct fields are private; construction goes through a constructor [R:private-fields-only]

> Partly enforced by hook:no-pub-fields; the second half of the rule -- that construction goes through a constructor enforcing the invariant -- which a field being private does not give you, and any Rust file outside a `src/` tree is held by this instruction alone.

Domain types have private fields. The only way to construct one is a smart constructor that
enforces the invariant and returns a `Result`. The only way to read one is an accessor. Rust
1.99.1, outside the two modules:

```rust
mod open { pub struct Port { pub number: u16 } }
mod closed { pub struct Port { number: u16 } }

let p = open::Port { number: 0 };   // builds: no constructor ran
let q = closed::Port { number: 0 }; // error[E0451]: field `number` of struct
                                    // `closed::Port` is private
```

* **Make every field of a domain type private.** A `pub` field is a second constructor that
  checks nothing. Every guarantee the smart constructor establishes is void the moment a caller
  can write the field directly, and the type's name goes on claiming it. It is the same defect as
  a validator that some call sites skip, moved from the function layer down to the field layer,
  where it is harder to see.
* **Hand out the narrowest borrow the caller can use**: `fn host(&self) -> &str`, not `&String`.
  Never hand out `&mut` to a field the invariant depends on; give a method, as below.
* **Where a caller genuinely must change the value, give it a method that re-establishes the
  invariant**, or one that consumes the value and mints a new one.

Failure-mode check: **can code outside this module build or change a value without passing the
constructor's check?**

`[R:parse-dont-validate]` is what the constructor does; this rule is what makes it the only door.

## Seal a trait whose set of implementors is closed [R:seal-closed-trait-sets]

When a trait exists to describe a fixed family, seal it, so only this crate can implement it. The
kinds of unit, the supported wire formats and the stages of a protocol are such families:

```rust
mod private { pub trait Sealed {} }
pub trait UnitKind: private::Sealed { fn path_suffix() -> &'static str; }
```

* **Seal by default where the set is closed today.** The point is not to be unwelcoming.
  "Closed" is either a fact the compiler enforces or a sentence in a doc comment.
* **Leave the trait open only where third-party implementations are a deliberate feature.** An
  unsealed trait can never gain a required method without a breaking change. It can never be
  reasoned about as a whole set. It can never assume it has seen every implementor, yet the code
  around it is written as though it can. A match over the set, an invariant across its members or
  an optimisation that assumes it fixed is then wrong, with no compile error to say so.
* **Seal now rather than later.** Opening a sealed trait later is additive and painless. Closing
  an open one is a breaking change, which in practice means it never happens.

Failure-mode check: **can a crate outside this one implement the trait, and does any code here
assume it cannot?**

## Builders make a missing required field a compile error [R:typestate-builder-for-required-fields]

In a typestate builder, an incomplete build is not an error value to handle but a method that does
not exist:

```rust
pub struct Missing;
pub struct Present;
pub struct ServerBuilder<HasHost, HasUser> { /* ... */ }
impl ServerBuilder<Present, Present> { pub fn build(self) -> Server { /* ... */ } }
```

* **Track each required field in a phantom type parameter.** `Missing` and `Present` record
  whether it is set.
* **Implement `build()` only for the fully populated combination.** Compare the alternative:
  `build()` returns `Result<_, MissingField>`, and every caller writes the same `?`. One caller
  may swallow the error outright. Worse, the one who writes `unwrap_or_default()` ships a server
  pointing at nothing.
* **Keep optional fields as plain setters.** Only what is genuinely required earns a parameter.
* **Beyond three or four required fields, take a required-arguments struct in `new()` instead.**
  There the parameter list costs more than the problem. The same omission is still a compile
  error, with none of the machinery.

Failure-mode check: **if a caller leaves out a required field, does the call still compile?**

`[R:typestate-for-protocols]`: this rule applies the same remedy to construction rather than to
sequence; a different illegal thing.

## Typestate for protocols: out-of-order calls must not compile [R:typestate-for-protocols]

Each step consumes the value in one state and produces it in the next. A method that is invalid
in the current state does not exist, and calling it is a compile error. Run on rustc 1.99.1:

```rust
struct Connection<S> { stage: S }
impl Connection<Connected> {
    fn authenticate(self) -> Connection<Authenticated> { todo!() }
}
impl Connection<Authenticated> {
    fn send(&self, msg: &[u8]) { todo!() }
}

conn.send(b"ping");  // conn: Connection<Connected>
// error[E0599]: no method named `send` found for struct
//   `Connection<Connected>` in the current scope
```

* **When a sequence has rules, encode the stage in the type, not in a field.** Connect before
  authenticate, init before run, configure before start.
* **Make each step consume the value in one state and return it in the next.** A method then
  exists only in the states where it is valid.
* **Move a method that guards its stage at runtime onto the stage where it is valid.** A
  runtime `if !self.authenticated { return Err(...) }` in a method that the current stage must
  not have is the shape to look for.

Failure-mode check: **does any method check its stage at runtime, where the type could have made
the call impossible?**

`[R:make-illegal-states-unrepresentable]` applied to time rather than to structure: the illegal
thing is an operation at the wrong moment, not a contradictory pair of fields. The remedy is the
same: make it unrepresentable rather than guarded.

## Verify an absent cost; reputation and a fast benchmark both lie [R:verify-the-abstraction-compiled-away]

"Zero-cost" is a property of a particular abstraction, under a particular optimiser, on a
particular build profile. In Rust it is usually true. That is why it gets asserted instead of
checked, and why the cases where it is false survive review.

```rust
for _ in 0..N { sum(&data); }                        // unused: may vanish
for _ in 0..N { black_box(sum(black_box(&data))); }  // consumed: runs
```

* **Where the cost is load-bearing, look at what was emitted.** Load-bearing means a hot path,
  a latency budget or an allocation-free claim. Use `cargo asm` for the function, `cargo bloat`
  for the binary, and a benchmark on the profile that actually ships.
* **Measure the profile that ships, not a debug build.** A debug build proves nothing about a
  release binary. A newtype that is free at `opt-level = 3` need not be at `opt-level = 0`;
  the two are different programs.
* **Find the configuration where the claim fails, then bound it or drop the claim.** Ask the
  failure-mode question that `[R:measure-cost-per-task]` states in the general case: under what
  configuration does this cost exactly what it was chosen not to cost? Examples: a
  `#[repr(transparent)]` newtype crossing an FFI boundary, an iterator chain that fails to fuse
  because the closure captures by reference, a generic that is never monomorphised because it
  went out through a trait object.
* **Read the emitted code for a benchmark as readily as for a claim.** The same optimiser runs
  the other way, and that half is more dangerous because it arrives carrying a measurement. A
  microbenchmark whose result is never used, or whose input is a compile-time constant, is dead
  code. The optimiser deletes the work, and the harness times an empty loop.
* **Consume every result through a black box the optimiser cannot see through**:
  `std::hint::black_box`, or JMH's `Blackhole`.
* **Treat a figure at or near zero as a defect report on the harness** until the assembly says
  otherwise. Such a reading means "this did not happen", not "this is fast", and the output
  cannot tell the two apart. An implausibly good number is the only signal. It is also exactly
  what the author was hoping for.
* **Establish an absent cost by reading emitted code.** An absent cost is a fact about emitted
  code, so both halves are one act. Reputation asserts it without measuring. A deleted
  benchmark measures without establishing it.
* **Where the cost is not load-bearing, make no claim at all.** An unverified performance
  assertion in a doc comment is read as a measured one.

Failure-mode check: **did I read the emitted code, on the profile that ships, before claiming
this cost is absent?**

`[R:verify-through-production-path]` applied to code generation: a claim measured on a build the
user never runs is evidence about that build alone.

## A test fixture must work on every OS the repository runs on [R:xplat-fixtures]

> Partly enforced by hook:no-constructed-target-path; uncanonicalised path comparison, stray CRs in another tool's output, and interpreter stubs is held by this instruction alone.

A test that passes only on the machine that wrote it is a latent lie, and an expensive one. It
does not fail; it certifies.

```rust
let bin = Path::new("target/debug/relearn"); // no CARGO_TARGET_DIR, no .exe
let bin = env!("CARGO_BIN_EXE_relearn");    // right on every OS
```

* **Where the repository is worked on from more than one OS, write each fixture for every one
  of them.** This covers every fixture that spawns a process, locates a binary, compares
  filesystem paths or parses another tool's output. A fixture that is not written for an OS
  reports success on the authoring OS indefinitely.
* **Locate a sibling binary from the running test, never from a constructed path.** For the
  bins of the crate under test, use `CARGO_BIN_EXE_*`, which exists only for those. For
  anything else, start at `current_exe()`, pop `deps`, pop the profile directory, and join the
  name with `std::env::consts::EXE_SUFFIX`.
* **Replace a literal `target/<profile>/<name>` with one of those two.** The literal ignores
  both `CARGO_TARGET_DIR` and the platform's executable suffix. Its failure is an exec error,
  not a missing-file error, so it reads as a broken binary rather than a broken path.
* **Write a fixture that must run as a child process as a small program in the repository's
  language.** Compile it once per test run into `CARGO_TARGET_TMPDIR`, behind a `OnceLock`.
  The toolchain is guaranteed present wherever the tests run; an interpreter is not. A
  shell-script stub runs only where its shell does.
* **When generating that program's source, write the payload with a byte-level write.** A
  formatting macro parses braces in the payload as format placeholders.
* **Canonicalize both sides before any path comparison.** On Windows, `canonicalize` returns
  the extended-length form. A prefix or equality assertion against a raw path then fails for a
  path that is in fact correct.
* **Strip carriage returns from another tool's output before comparing it.** Many ports end
  lines with CRLF. Capturing a command's output removes the trailing newline but leaves the
  final line's CR. Exactly one record per stream then carries a stray byte and never matches
  its twin. The result looks like real drift and is invisible on the other OS. The check stays
  red, and an always-red check is a muted check.
* **Count a green run as evidence for the OS it ran on, and no other.** A fixture recorded as
  an enforcing artefact on the strength of a single-platform run is a claim about a guarantee.
  That guarantee was never tested where it was most likely to break.

Failure-mode check: **has this fixture run green on every OS the repository runs on?**

This rule is the in-flight half of a pair:

* This rule governs bytes in flight: what a tool emits into a pipe at runtime. No file
  attribute can reach them, so the fix belongs at the consuming end.
* Its sibling governs bytes at rest: what a checkout puts on disk, fixed once and structurally
  in `.gitattributes`.
* A repository can satisfy either and fail the other.

<!-- relearn:generated v0.1.0 sha256=11fcf81073f211e6dacd33f04ad1337134e716d9dccf726ac8e0745eabe0eaf2 rules=R:a-canonical-path-is-for-comparing,R:a-closed-pipe-is-a-normal-end,R:a-comparator-is-a-total-order,R:a-macro-names-its-paths-in-full,R:a-path-is-not-a-string,R:a-refcell-borrow-ends-before-other-code-runs,R:a-rust-file-holds-more-than-rust,R:a-string-is-cut-at-a-char-boundary,R:an-unsigned-subtraction-checks-first,R:async-all-the-way,R:borrow-in-signatures,R:bytes-from-outside-never-reach-a-panic,R:design-types-first,R:each-feature-builds-alone,R:errors-name-what-failed,R:justify-every-clone,R:module-visibility-is-deliberate,R:must-use-on-consequential-returns,R:newtype-liberally,R:no-anyhow-in-libraries,R:no-let-underscore-on-a-local,R:no-unwrap-in-production,R:parse-dont-validate,R:parse-wide-then-range-check,R:private-fields-only,R:seal-closed-trait-sets,R:typestate-builder-for-required-fields,R:typestate-for-protocols,R:verify-the-abstraction-compiled-away,R:xplat-fixtures -- DO NOT EDIT; regenerate with `relearn build` -->
