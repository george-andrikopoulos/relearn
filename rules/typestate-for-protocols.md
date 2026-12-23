+++
tag = "R:typestate-for-protocols"
title = "Typestate for protocols: out-of-order calls must not compile"
error_class = "Encoding a protocol's stage as runtime data on one type, so a method invalid in the current stage still exists and must be rejected at runtime"
home = { kind = "domain", name = "rust" }
created = "2026-08-22"
origin = "codified"
status = { kind = "partial", by = "type:transitions-that-consume-the-state + pack-detector:ast-grep[stage-as-a-field] + lint:clippy::struct_excessive_bools[max-struct-bools=1]", uncovered = "a stage in a field with an unusual name, or one that a called function checks", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-22 from the standing rust-typedd discipline (~/.claude/skills/rust-typedd/SKILL.md, Core practices, revised 2026-07-22) and Pattern 3 of ~/.claude/CLAUDE.md, which carries the DbusConnection<Disconnected|Connected|Authenticated> worked example. Ported as part of consolidating the Rust discipline into one home."
published_incident = "Codified from a standing type-design discipline rather than mined from a failure — deliberate policy, stated in prose in a hand-maintained layer for months before it became a rule that could travel. The practice: where a sequence has rules — connect before authenticate, initialise before run — encode the stage in the type rather than in a field, so an operation at the wrong moment is a method that does not exist instead of a runtime guard somebody has to remember to write. A check for a state that should not be reachable yet is the shape to look for."
+++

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
