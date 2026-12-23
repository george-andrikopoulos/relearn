+++
tag = "R:seal-closed-trait-sets"
title = "Seal a trait whose set of implementors is closed"
error_class = "Leaving a public trait for a closed family implementable outside the crate, so the set silently gains members and code assuming it fixed is wrong with no compile error"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "pack-detector:ast-grep[trait-open-or-sealed] + type:a-private-supertrait", uncovered = "whether the reason written above an open trait is true", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from Pattern 8 of ~/.claude/CLAUDE.md, which states it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: where a trait describes a closed family, sealing it makes closed a fact the compiler enforces rather than a sentence in a doc comment. An open trait can never gain a required method without breaking somebody, and can never assume it has seen every implementor — yet the code around it gets written as though it can."
+++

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
