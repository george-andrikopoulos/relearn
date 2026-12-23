+++
tag = "R:a-condition-comes-before-its-instruction"
title = "Put the condition, goal or place before the instruction it governs"
error_class = "Writing an instruction first and its condition after it, so a reader it does not concern has already acted before learning that"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "Google developer documentation style guide, Sentence structure and Procedures; digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Avoid exceptions to exceptions -- read 2026-12-21"
status = { kind = "partial", by = "lint:vale:House.ConditionFirst", uncovered = "whether a condition that comes in a later sentence, or after an unlisted verb, is put first", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. Google states the reason: mentioning the circumstance first lets the reader skip the instruction if it does not apply."
+++

```text
Before: Click Delete if you want to delete the entire document.
After:  To delete the entire document, click Delete.

Before: Add the feature flag in Cargo.toml.
After:  In Cargo.toml, add the feature flag.
```

* **Put the "if", "when" or "to" clause first.** A reader it does not concern can then skip the
  instruction.
* **Put the place before the action**: the file, the screen or the shell, then what to do there.
* **One condition per instruction.** An exception that contains an exception is a double negative in
  disguise: write two instructions, or a table with one row per case
  (`[R:say-what-to-do]`).

Failure-mode check: **can a reader this does not apply to tell that before acting on it?**
