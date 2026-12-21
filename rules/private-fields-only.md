+++
tag = "R:private-fields-only"
title = "Struct fields are private; construction goes through a constructor"
error_class = "Making a domain type's field public, so a value can be built or mutated into a state its own constructor would reject, and the invariant the type advertises is unenforceable"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "hook:no-pub-fields", uncovered = "the second half of the rule -- that construction goes through a constructor enforcing the invariant -- which a field being private does not give you, and any Rust file outside a `src/` tree", date = "2026-09-19" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from Pattern 6 and the General Coding Rules of ~/.claude/CLAUDE.md, which state it in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library -- so they reached Claude through the always-on boot index and reached no other assistant at all. A practice that lives in one vendor's instruction layer only is the vendor lock this tool exists to remove."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: a public field is a second constructor that checks nothing. Every guarantee the smart constructor establishes is void the moment a caller can write the field directly, and the type's name goes on claiming it — the same defect as a validator some call sites skip, moved down to the field where it is harder to see."

[[detector]]
name = "no-pub-fields"
engine = "line-regex"
pattern = '^[[:space:]]*pub[[:space:]]+[a-z_][a-zA-Z0-9_]*[[:space:]]*:'
comment = "//"
allow = "allow:pub-field"
files = ["src/**/*.rs"]
exclude = ["**/tests/**", "**/benches/**", "**/examples/**", "**/tests.rs", "**/*_test.rs", "**/*_tests.rs", "**/*test_*.rs"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "A pub field lets a caller build a value the constructor would have refused. Make the field private and give the type a smart constructor and a getter. A field that truly must be public is marked on its line."

[[detector.fixture]]
path = "src/lib.rs"
input = '    pub port: u16,'
expect = "hit"

[[detector.fixture]]
path = "src/lib.rs"
input = '    port: u16,'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = 'pub fn port(&self) -> u16 { self.port }'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = 'pub struct Port(u16);'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = 'pub const MAX_PORT: u16 = 65535;'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = '    pub port: u16, // allow:pub-field'
expect = "clean"

[[detector.fixture]]
path = "src/lib.rs"
input = '    // pub port: u16,'
expect = "clean"

[[detector.fixture]]
path = "src/wire_test.rs"
input = '    pub port: u16,'
expect = "clean"
+++

Domain types have private fields. The only way to construct one is a smart constructor that
enforces the invariant and returns a `Result`. The only way to read one is an accessor. Rust
1.99.1, outside the two modules:

```rust
mod open { pub struct Port { pub number: u16 } }
mod closed { pub struct Port { number: u16 } }

let p = open::Port { number: 0 };   // builds: no constructor ran
let q = closed::Port { number: 0 }; // error[E0451]: field `number` of struct
                                    // `closed::Port` is private
```

* **Make every field of a domain type private.** A `pub` field is a second constructor that
  checks nothing. Every guarantee the smart constructor establishes is void the moment a caller
  can write the field directly, and the type's name goes on claiming it. It is the same defect as
  a validator that some call sites skip, moved from the function layer down to the field layer,
  where it is harder to see.
* **Hand out the narrowest borrow the caller can use**: `fn host(&self) -> &str`, not `&String`.
  Never hand out `&mut` to a field the invariant depends on; give a method, as below.
* **Where a caller genuinely must change the value, give it a method that re-establishes the
  invariant**, or one that consumes the value and mints a new one.

Failure-mode check: **can code outside this module build or change a value without passing the
constructor's check?**

`[R:parse-dont-validate]` is what the constructor does; this rule is what makes it the only door.
