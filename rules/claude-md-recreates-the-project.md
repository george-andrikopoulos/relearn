+++
tag = "R:claude-md-recreates-the-project"
title = "The project charter is written to the recreation standard"
error_class = "Writing the project charter as what the code is rather than what rebuilding it needs, so the next reader re-litigates or silently reverses decisions whose reasons it never recorded"
home = { kind = "domain", name = "project-files" }
created = "2026-08-25"
origin = "codified"
status = { kind = "partial", by = "pack-test:charter-has-its-parts + pack-test:doc-command-exists", uncovered = "whether each reason is the real one, and whether every decision is there", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-25 from ~/.claude/skills/project-discipline/SKILL.md, the artefact that defines the practice. Surfaced in the same 2026-08-25 audit that found the repository discipline absent from the emitted rule library while the type discipline was fully present. This repository's own CLAUDE.md opens by stating the standard -- *from this file alone, this project could be rebuilt* -- and check 4 of its definition of done exists to keep that sentence true, but no rule in the library said so, so the standard travelled to no assistant that does not load the project-discipline skill."
published_incident = "Codified from a standing repository discipline rather than mined from a failure. It surfaced in an audit of an emitted instruction pack, which carried no rule about that discipline at all while the type-design half was fully present — so one of the two disciplines the author works by reached every assistant and the other reached none. The practice: the project charter is written so that the project could be rebuilt from it alone — what this is, why the decisions were made, what must never break. A charter that merely orients a reader is one nobody notices has gone stale, because nothing depends on it being true."
+++

Write the project charter so that the project could be rebuilt from it alone. That is the bar,
and it is testable.

```text
Without its why:  Decision: one parser reads the rule files.
With its why:     Decision: one parser reads the rule files.
                  Why: a second parser drifts, and the files then mean two things.
```

* **Test the charter against the bar.** Hand the file to someone with the toolchain and nothing
  else. Ask what they could not reconstruct.
* **Put five things in it.** The purpose, the core design decisions with their reasons, the
  invariants that must never break, the commands to build, run and test, and pointers to the
  other standing documents.
* **Write the reason beside every decision.** The reasons are the part that decays first and
  matters most. A decision recorded without its why is indistinguishable from an accident.
  Its reasons then live only in the head of whoever made it. The next reader then either reverses it or preserves it superstitiously, and both are expensive.
* **On every change that touches design, ask whether this file could still recreate the
  project.** Ask it explicitly, as a question rather than a glance. Skipping that check is how the
  standard becomes a lie. It happens not in one edit but in twenty, each individually defensible.
* **Keep the charter to the project layer and nothing else.** Reference domain rules from it;
  never copy them into it.

Failure-mode check: **could this file still recreate the project?**

* `[R:five-files-no-more]`: why domain rules are referenced from the charter, never copied in.
* `[R:guarantee-needs-a-reader]`: a claim the charter makes about an enforcing control is subject
  to it like any other.
