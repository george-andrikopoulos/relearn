+++
tag = "R:borrow-in-signatures"
title = "Take a borrow in the signature unless the function needs to own"
error_class = "Typing a parameter String or Vec<T> when the body only reads it, so every caller must allocate, or surrender ownership it still needs and then clone to get it back"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::needless_pass_by_value + lint:clippy::ptr_arg", uncovered = "an owned parameter of an async function or a trait method", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from the General Coding Rules of ~/.claude/CLAUDE.md, which state it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: a signature is a statement about what a function needs, and an owned parameter says it will keep the value — so when the body only reads, every caller pays for an allocation to satisfy a claim that is not true. The real cost is that it propagates: callers clone to satisfy it, and their callers clone to satisfy that."

[[detector]]
name = "pass-by-value-lint-on"
engine = "lint-enabled"
lint = "clippy::needless_pass_by_value"
groups = ["clippy::pedantic"]
default = "allow"
files = ["Cargo.toml", "src/lib.rs", "src/main.rs"]
events = ["repository-gate"]
action = "block"
message = "clippy's needless_pass_by_value is not switched on, so an owned parameter the body only reads compiles silently. Set it, or clippy::pedantic, to warn or deny in [lints.clippy] of Cargo.toml (or [workspace.lints.clippy]), and keep it out of any allow."

[[detector.fixture]]
records = ["Cargo.toml\tunsafe_code\tforbid"]
expect = "hit"

[[detector.fixture]]
records = ["Cargo.toml\tclippy::pedantic\twarn", "src/lib.rs\tclippy::needless_pass_by_value\tallow"]
expect = "hit"

[[detector.fixture]]
records = ["Cargo.toml\tclippy::pedantic\twarn"]
expect = "clean"

[[detector.fixture]]
records = ["src/main.rs\tclippy::needless_pass_by_value\tdeny"]
expect = "clean"
+++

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
