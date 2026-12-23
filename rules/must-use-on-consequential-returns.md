+++
tag = "R:must-use-on-consequential-returns"
title = "Mark consequential return values #[must_use]"
error_class = "Leaving #[must_use] off a function, or off its return type, whose return is its outcome, so a bare call drops a failure or the call's whole product with no diagnostic"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::must_use_candidate + compiler:rustc::unused_results + type:held::shapes::Receipt", uncovered = "a consequential return whose caller is in a project without these lints", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from the General Coding Rules of ~/.claude/CLAUDE.md, which state it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: mark a consequential return so the compiler flags a discarded outcome at every call site, present and future, instead of leaving it to a reviewer to notice one bare statement among a hundred. Put it on the type where the type is always consequential, because that travels to functions written later by people who never read the rule."
+++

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
