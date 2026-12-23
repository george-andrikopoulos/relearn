+++
tag = "R:features-ledger-names-its-artefact"
title = "Every feature-ledger entry names the artefact that enforces it, or declares itself exposed"
error_class = "Recording a feature in the behaviour contract without naming its enforcing artefact, so a documented wish is indistinguishable from a documented guarantee and the ledger certifies coverage it lacks"
home = { kind = "domain", name = "project-files" }
created = "2026-08-25"
origin = "codified"
status = { kind = "partial", by = "pack-test:ledger-artefact-is-real", uncovered = "whether every feature has a row, and whether its artefact can see the failure", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-25 from ~/.claude/skills/project-discipline/SKILL.md, the artefact that defines the practice, and specified in *Aiming the Stochastic Machine* (Zenodo, doi:10.5281/zenodo.22083202), whose section 9 names the format's sharpest limit -- the column records enforcement, not invocation. The anchoring failure is real and dated: a security IP allowlist shipped in ha-mcp v0.7.0 (2026-07-16) passing every smoke gate through a dev override while the production wiring produced non-JSON, so the headline security feature would have shipped silently disabled, failing open. Surfaced for porting on 2026-08-25, when the emitted Copilot pack was found to carry no rule about the repository discipline at all."
published_incident = "Codified from a standing repository discipline rather than mined from a failure. It surfaced in an audit of an emitted instruction pack, which carried no rule about that discipline at all while the type-design half was fully present — so one of the two disciplines the author works by reached every assistant and the other reached none. The practice: every entry in the behaviour ledger names the artefact that enforces it, or declares itself unenforced in as many words. The format's sharpest limit is that the column records enforcement and never invocation — an artefact can be named, be real, and never run — so the invocation belongs beside it."

[[detector]]
name = "ledger-entry-names-artefact"
engine = "sections"
heading = 3
require = '[Ee]nforced by|NOTHING YET'
files = ["**/FEATURES.md"]
events = ["claude-code-pre-tool-use", "claude-code-post-tool-use", "git-pre-commit"]
action = "block"
message = "A behaviour-ledger entry names no enforcing artefact. Every level-3 entry carries an Enforced by line naming the type, property test or unit test that holds it, or says NOTHING YET and goes to TODO.md. An Enforced by line placed under the next heading belongs to that entry, not this one."

[[detector.fixture]]
path = "FEATURES.md"
input = "# Features\n\n## Parsing\n\n### Widgets parse\nWhat: a widget is parsed once.\n**Enforced by:** `widget::parse` tests.\n\n### Gizmos render\nWhat: a gizmo renders in colour.\n"
expect = "hit"

[[detector.fixture]]
path = "docs/FEATURES.md"
input = "## Parsing\n\n### Widgets parse\nWhat: a widget is parsed once.\n\n### Widgets parse twice\nWhat: the same widget twice.\n**Enforced by:** `widget::parse` tests.\n"
expect = "hit"

[[detector.fixture]]
path = "FEATURES.md"
input = "# Features\n\n## Parsing\n\n### Widgets parse\nWhat: a widget is parsed once.\n#### Detail\n**Enforced by:** `widget::parse` tests.\n\n### Gizmos render\nWhat: a gizmo renders in colour.\nNOTHING YET, exposed; carried in TODO.md.\n\n```text\n### not an entry\n```\n"
expect = "clean"

[[detector.fixture]]
path = "README.md"
input = "### An entry with nothing\n"
expect = "clean"
+++

Every entry in the behaviour contract names the artefact that enforces it, or declares itself
exposed.

```markdown
### Widgets parse
What: a widget is parsed once.
**Enforced by:** `widget::parse` tests, run by `cargo test --workspace`.

### Gizmos render
What: a gizmo renders in colour.
NOTHING YET, exposed; carried in TODO.md.
```

* **Name the enforcing artefact in every entry.** It is the type that makes violation
  unrepresentable, the property test that covers the space, or the named unit test that pins the
  case. No entry goes without one.
* **If a feature genuinely cannot be enforced yet, say so in those words: exposed, nothing yet.**
  The gap goes to the open-work list until it closes. That is not a failure of the ledger; it is
  the ledger working. A row must never read like a guarantee because it is written in the same
  voice as the rows beside it.
* **Prefer the artefact highest in the hierarchy that can hold the guarantee.** A type beats a
  property test, and a property test beats a unit test.
* **Name an artefact that exercises the wired behaviour, not the component alone.** A type's own
  unit tests prove the type works. They say nothing about whether anything produces or consumes
  it. `[R:wired-artifact]` is the sharp edge here.
* **Record the invocation, not only the artefact.** A test that exists and is never run is
  enforcement on paper. Name the command. The command named must be the one the pipeline actually
  takes.
* **Watch for a gate whose green invocation needs a flag.** Such a gate teaches every reader that
  the default is noisy. That is how a control decays into
  decoration.

Failure-mode check: **for each entry, which artefact holds it, and which command runs that
artefact?**

`[R:definition-of-done-every-change]`: the ledger is load-bearing only if it is read before every
change, and that is why it is that rule's second check rather than a courtesy.
