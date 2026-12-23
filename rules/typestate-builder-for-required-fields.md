+++
tag = "R:typestate-builder-for-required-fields"
title = "Builders make a missing required field a compile error"
error_class = "Writing a builder whose build() is always callable, so a missing required field surfaces at run time instead of as a compile error"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "type:build-on-the-complete-state-only + pack-detector:ast-grep[missing-field-found-in-build]", uncovered = "a `build()` that fills in a default for a missing field", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from Pattern 4 of ~/.claude/CLAUDE.md, which states it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: track each required field in a type parameter so an incomplete build is not an error value to handle but a method that does not exist. The alternative returns a result every caller handles identically, until the one caller who defaults it ships something pointing at nothing."
+++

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
