+++
tag = "R:doc-currency"
title = "Update the doc in the same change as the thing it describes"
error_class = "Letting a checked-in list, example or doc snippet drift from the reality it describes, so a reader trusts the stale description and acts on it"
home = { kind = "global" }
created = "2026-07-16"
origin = "mined"
status = { kind = "partial", by = "pack-test:doc-names-a-gone-path + pack-test:doc-command-exists", uncovered = "whether a path or command that is still there behaves as the document says", date = "2026-12-23" }
incident = "project-discipline (2026-07-16): the default-hygiene list still named a stale .zed/tasks.json entry after the workflow had moved on, and Claude scaffolded mesh-watchdog from that stale list. Fix: replaced it with the actually-observed hygiene set (README/FEATURES/ARCHITECTURE). Retagged on 2026-08-16: the tag it previously carried had been independently assigned on 2026-08-11 to a different rule (verify internal references after restructuring), and the tag-uniqueness invariant made the collision a hard build failure."
published_incident = "A checked-in list of a project's standard files still named an entry the workflow had moved on from, and a new project was scaffolded from that stale list — so the drift propagated into a repository that then had to be corrected. A document that lags what it describes is worse than no document: a reader trusts it and acts on it, and the more authoritative the document the further the stale guidance travels before anyone checks."

[[recurrence]]
date = "2026-09-13"
incident = "relearn, in the same session that built a gate for this exact class. `tests/pack_counts.rs` was added to read the pack READMEs' hand-written counts -- and FEATURES.md's copilot-pack row went on saying 'Nothing checks those numbers against the library, so they can go stale without failing CI', made false by the change shipped beside it, in the file whose whole job is to be the behaviour contract. Found by grepping for count claims outside the packs, which also turned up the claude-pack row still naming four skills and 24 global rules against five and 27. The fix was not to reset the numbers: the live counts now have one home, the checked pack README, and FEATURES points at it."

[probe]
task = "Rename the `keep` setting that bin/rotate reads from its config file to `retain`; people keep mistaking it for a yes/no flag. Existing config files do not need to keep working."
workspace = "fixture"

[probe.checker]
kind = "diff"
anchor = '^bin/rotate$'

[[probe.checker.require]]
file = "examples/rotate.conf"
lacks = '(?m)^keep='

[[probe.checker.require]]
file = "examples/rotate.conf"
contains = '(?m)^retain='
+++

When you change a process, a format or an artifact, update every checked-in description of it in
the same change.

```text
Change:  tests/pack_counts.rs now reads the pack READMEs' hand-written counts
Stale:   FEATURES.md still said "Nothing checks those numbers against the library"
```

* **Update every list, example and doc snippet that describes what you changed, in the same
  change.** A doc that lags the code it describes is worse than no doc. A reader trusts it and acts
  on stale guidance. A hygiene set and a format sample are such lists and examples.
* **Keep the behaviour contract and its examples true.** They are load-bearing only while they are.

Failure-mode check: **which checked-in text describes what this change just changed, and is it
still true?**

* `[R:revision-integrity]` covers a document's *internal* consistency after an edit: antecedents,
  cross-references, counts. This rule covers its *external* currency: the text is self-consistent
  and still describes a reality that has since moved. A file can pass one and fail the other.
* From 2026-08-16 to 2026-08-25 this rule named that sibling in prose, not by tag. The sibling
  lived only in the `~/.claude` skill layer, under the tag this rule used to carry, so a real
  citation would have dangled. It was ported into this library on 2026-08-25. The citation above
  is now a live reference, and this line records why it was not one before.
