+++
tag = "R:async-all-the-way"
title = "Async is async all the way down"
error_class = "Making a blocking call inside an async context, so a runtime worker thread parks and every unrelated task scheduled on it stalls"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "hook:no-block-on-in-async + lint:clippy::disallowed_methods[R:async-all-the-way] + pack-test:held::blocking::NeverBlocks", uncovered = "every other way a runtime thread is blocked inside async -- synchronous file and network I/O, a std::sync lock held across an await, a long CPU section never handed to spawn_blocking -- and any Rust file outside a `src/` tree", date = "2026-09-19" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from the General Coding Rules of ~/.claude/CLAUDE.md, which state it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: a blocking call inside asynchronous code does not delay one task, it removes a worker from the pool and delays every task that would have run there. The victims are unrelated to the code that blocked, so the symptom is unexplained tail latency somewhere else entirely and is close to unattributable afterwards."

[[detector]]
name = "no-block-on-in-async"
engine = "line-regex"
pattern = '\bblock_on[[:space:]]*\('
comment = "//"
allow = "allow:block-on"
files = ["src/**/*.rs"]
exclude = ["**/tests/**", "**/benches/**", "**/examples/**", "**/tests.rs", "**/*_test.rs", "**/*_tests.rs", "**/*test_*.rs"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "block_on inside async code stalls every task on the thread. Await the future, or move blocking work to spawn_blocking and await its handle. Top-of-stack glue that builds a runtime in a sync main is marked on its line."

[[detector.fixture]]
path = "src/lib.rs"
input = 'let v = rt.block_on(fetch());'
expect = "hit"

[[detector.fixture]]
path = "src/lib.rs"
input = 'let v = block_on(fetch());'
expect = "hit"

[[detector.fixture]]
path = "src/lib.rs"
input = 'let v = fetch().await;'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = 'let v = my_block_on(fetch());'
expect = "clean"

[[detector.fixture]]
path = "src/main.rs"
input = 'rt.block_on(async_main()) // allow:block-on'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = '// never call block_on( here'
expect = "clean"

[[detector.fixture]]
path = "benches/load.rs"
input = 'rt.block_on(run());'
expect = "clean"
+++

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
