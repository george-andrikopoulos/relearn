+++
tag = "R:a-macro-names-its-paths-in-full"
title = "Write every path in a macro so that it holds in a stranger's file"
error_class = "Writing Ok, Result, a helper's bare name or a dependency's name in a macro's output, so that the macro works in its own crate and fails where the caller has a type of that name or no such dependency"
home = { kind = "domain", name = "rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits serde b60e4092, 1e36ef55; sea-orm cbbd63e5, 13d383e4; indexmap c067355; bevy 4b525ebb6; tokio b4c3246d, 97d06ae1; polars 4c0d857a5; rust-libp2p 93ff335c; clap 6dc8353f; wasmtime 8da3de675 -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:ast-grep[bare-name-in-a-macro] + lint:clippy::crate_in_macro_def + pack-test:a-hostile-caller-compiles", uncovered = "a macro inside another macro, a bare constant, an arm that no test calls, and a procedural macro", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it. In sea-orm a name that the derive macro had made up could be the same as one of the user's. serde and clap had a neighbouring mistake: one made-up name with two different spans."
+++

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
