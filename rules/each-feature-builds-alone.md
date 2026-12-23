+++
tag = "R:each-feature-builds-alone"
title = "Build each crate and each feature on its own in the gate"
error_class = "Checking only the whole workspace, where Cargo joins the features of all members, so that a crate which forgot a feature or a cfg builds here and fails for the person who depends on it alone"
home = { kind = "domain", name = "rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits diesel 43fb47bb; sea-orm 68cad629; swc b70c5f8ade; rustup 41e26d9e; quinn 48ed425d, f28cb3d8; nushell 9d3157963; polars b807825c5; tokio 52cd2400; ruff 28b5a868d; rustls 37cf551f, 121d813c; wasmtime bc06450a0; reqwest 0bfa526; serde 99bc52f6 -- read 2026-12-23"
status = { kind = "partial", by = "compiler:cargo-hack[--each-feature --no-dev-deps] + compiler:rustc::unexpected_cfgs", uncovered = "a pair of features that fails together, and another target", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Twelve projects had fixed it. quinn, tokio and polars had each left out a feature that their own code needed."
+++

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
