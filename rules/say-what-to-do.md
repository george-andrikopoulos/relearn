+++
tag = "R:say-what-to-do"
title = "Say what to do, not only what to avoid"
error_class = "Writing an instruction as negatives, double negatives or exceptions to exceptions, so the reader must work out what is allowed and can act on a misreading"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use positive language, Avoid double negatives, and Avoid exceptions to exceptions -- read 2026-12-21"
status = { kind = "partial", by = "lint:vale:House.SayWhatToDo", uncovered = "whether a single negative hides what is allowed", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. Across the library there is a not, no or never every 40 words; in make-illegal-states-unrepresentable, one every 12."
+++

```text
Before: Do not merge unless the build is not red.
After:  Merge only if the build is green.

Before: No fewer than two reviewers.
After:  At least two reviewers.
```

* **Lead with the action that is right.** A reader acts on what the sentence tells them to do. A
  negative leaves them to work out the positive.
* **Replace double negatives**: "at least" for "no fewer than", "only if" for "not ... unless".
* **Rewrite an exception to an exception** as separate positive cases, or as a table with one row per
  case.
* **Keep "never" for a hard line, and give the replacement beside it**: "Never splice a value into
  SQL; bind it." A rule about a mistake needs one negative. It rarely needs three.

Failure-mode check: **after one reading, can the reader say what to do, and not only what to avoid?**
