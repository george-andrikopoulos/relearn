+++
tag = "R:module-visibility-is-deliberate"
title = "Modules are the encapsulation boundary; pub is a deliberate export"
error_class = "Marking items pub by reflex, so a crate's internal structure becomes its public API and every later change to it is a breaking change nobody chose to make"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "compiler:rustc::unreachable_pub", uncovered = "a reachable `pub` that nobody chose", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from the General Coding Rules of ~/.claude/CLAUDE.md, which state it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: visibility is the only statement a compiler can check about what may still be changed freely. A public item is cheap to add and expensive to remove — once it is public the module cannot be reorganised and the helper written for one call site is a supported interface, none of which was decided."
+++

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
