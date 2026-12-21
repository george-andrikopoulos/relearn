+++
tag = "R:design-types-first"
title = "Design by writing the types first, before any logic"
error_class = "Starting a design with function bodies or with a failing test, so the type-level specification is back-filled to fit code that already exists instead of constraining it"
home = { kind = "domain", name = "rust" }
created = "2026-08-22"
origin = "codified"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: ported 2026-08-22 from the standing rust-typedd discipline (~/.claude/skills/rust-typedd/SKILL.md, 'Standing override' and 'Design by writing types first', revised 2026-07-22), which is deliberate policy rather than a reaction to one failure. Named in this repository's own CLAUDE.md as the design discipline it is built under."
published_incident = "Codified from a standing type-design discipline rather than mined from a failure — deliberate policy, stated in prose in a hand-maintained layer for months before it became a rule that could travel. The practice: sketch the types until the design falls out, then write the logic. A test samples points of the behaviour space; a type constrains the whole space and the compiler proves it everywhere, at compile time, for as long as the code exists. In an assistant-written codebase the type system is the only deterministic whole-space checker available, which is why this ordering supersedes a test-first default rather than sitting beside it."

[[recurrence]]
date = "2026-11-01"
incident = "A Rust project whose own charter is types-first. A write-time hook in the user layer, tdd-gate, blocked a source edit until some test file was dirty, and the session obeyed it -- then wrote 'tests before source' into the project's CLAUDE.md as though that were the project's discipline. The hook enforces test-first, the ordering this rule overrides. The rule was loaded and lost, because the hook fires and prose does not. Repaired by deleting the paragraph and committing the hook's own opt-out marker; the hook was retired the same day."

[[recurrence]]
date = "2026-11-01"
incident = "The same day, in the relearn repository: the same hook blocked the first source edit of a session building detector engines, and every later change in that session was written test-file-first to satisfy it. The tests named the types before they existed, so the design survived, but the ordering was the hook's rather than this rule's, and nothing noticed until the other project's occurrence was reported."
+++

Sketch the types until the design falls out, then write the logic. When the types are right, much
of the implementation writes itself, and many wrong implementations stop compiling.

* **Write the types before any function body or test.** The type-level sketch is the executable
  specification a test-first red phase is reaching for, and the stronger one. A test samples
  points of the behaviour space. A type constrains the whole space, and the compiler proves it
  everywhere, at compile time, for as long as the code exists.
* **In Rust, let this ordering supersede any test-first default.** Tests are not removed. They
  move down to the layer where they are the right tool.
* **Use property tests for behavioural laws the types cannot encode**, and unit tests as
  regression pins for past bugs.
* **Apply each guarantee at the strongest layer that can hold it.**

Failure-mode check: **which of these guarantees could move up a layer?** When reviewing, ask this
first, before "does it pass".
