+++
tag = "R:parse-dont-validate"
title = "Parse, don't validate"
error_class = "Re-validating already-checked data at interior call sites instead of carrying a witness newtype minted once at the boundary"
home = { kind = "domain", name = "rust" }
created = "2026-07-22"
origin = "mined"
status = { kind = "partial", by = "hook:no-free-validator", uncovered = "re-checking parsed data at interior call sites", date = "2026-11-02" }
incident = "Codified from the rust-typedd discipline (2026-07-22): validation scattered across call sites drifts, and an interior re-check that disagrees with the boundary check is a latent bug. R:parse-wide-then-range-check is the sharp edge of this same rule."
published_incident = "Validation scattered across call sites drifts: one site tightens, another is added without it, and an interior re-check that disagrees with the boundary check is a latent bug that reads as defensive programming. The remedy is to transform input into a type whose existence proves the check happened, once, at the perimeter — after which no interior code can be written that skips it, because there is nothing to skip."

[[detector]]
name = "no-free-validator"
engine = "line-regex"
pattern = '\bfn (validate|is_valid)[a-z0-9_]*[[:space:]]*(<[^>]*>)?\([^)]*\)[[:space:]]*->[[:space:]]*(bool|Result<\(\),)'
comment = "//"
allow = "allow:validator"
files = ["**/*.rs"]
exclude = ["**/tests/**", "**/benches/**", "**/examples/**", "**/tests.rs", "**/*_test.rs", "**/*_tests.rs"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "A validator that returns bool or Result<()> checks and then throws the proof away, so every interior caller must check again or trust that someone did. Parse instead: return the witness newtype, so holding one is the proof."

[[detector.fixture]]
path = "src/host.rs"
input = 'pub fn validate_host(s: &str) -> bool {'
expect = "hit"

[[detector.fixture]]
path = "src/host.rs"
input = 'fn is_valid_port(p: u32) -> bool {'
expect = "hit"

[[detector.fixture]]
path = "src/host.rs"
input = 'pub fn validate(s: &str) -> Result<(), HostError> {'
expect = "hit"

[[detector.fixture]]
path = "src/host.rs"
input = 'pub fn parse(s: &str) -> Result<Host, HostError> {'
expect = "clean"

[[detector.fixture]]
path = "src/host.rs"
input = 'pub fn validated(s: &str) -> Result<Host, HostError> {'
expect = "clean"

[[detector.fixture]]
path = "tests/host.rs"
input = 'fn is_valid_port(p: u32) -> bool {'
expect = "clean"
+++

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
