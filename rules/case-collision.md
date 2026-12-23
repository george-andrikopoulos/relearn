+++
tag = "R:case-collision"
title = "Check for a case-differing sibling before creating a file"
error_class = "Creating a file whose name differs from an existing one only by case or Unicode normalisation, so a repository synced to a case-insensitive filesystem silently merges or shadows the two"
home = { kind = "global" }
created = "2026-07-20"
origin = "mined"
status = { kind = "partial", by = "hook:no-case-collision + pack-test:names-differ-by-more-than-case", uncovered = "a folder whose name differs only by case, a non-ASCII or normalised twin at the write, and a file made by a shell command, git or another tool, until it is tracked and the pack test runs", date = "2026-12-23" }
incident = "Ferridis, 2026-07-20: the code architecture and its decisions log were written to ARCHITECTURE.md while a public design document architecture.md already existed. On ext4 these are two files; on NTFS they are one, and the repository syncs between both, so case-insensitive semantics are the binding constraint. Resolved by merging the code architecture into the existing file as a section rather than keeping a colliding name. Graduated the same day to hooks/no-case-collision.sh, which blocks the collision deterministically at Write time. Ported into this library 2026-08-25 with its graduated status intact, so the annotation names the control that now holds it."
published_incident = "Two files were created whose names differed only in case: a design document written in lower case, and a code-architecture document written in upper. On a case-sensitive filesystem these are two files; on a case-insensitive one they are a single file that silently takes whichever content was written last. The repository synchronised between both kinds, so the case-insensitive semantics were the binding constraint and one document was quietly overwriting the other. Resolved by merging the two rather than keeping a colliding name, and the class was later closed by a write-time check that refuses a name differing only in case from an existing one."

[[detector]]
name = "no-case-collision"
engine = "sibling-case"
files = ["**"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "On a case-insensitive filesystem the two names are one file, so this write would replace the existing one. Write into the existing file, or choose a name that differs by more than case."

[[detector.fixture]]
path = "docs/README.md"
siblings = ["readme.md"]
expect = "hit"

[[detector.fixture]]
path = "docs/NOTES.md"
siblings = ["readme.md"]
expect = "clean"

[[detector.fixture]]
path = "docs/readme.md"
siblings = ["readme.md"]
expect = "clean"
+++

Before creating any file, check for an existing sibling whose name differs only by case or by
Unicode normalisation.

```text
docs/readme.md   exists
docs/README.md   new: a second file where case matters, the same file where it does not
```

* **Treat the case-insensitive filesystem as the binding constraint** when a repository syncs
  between it and a case-sensitive one. There the two names are one file, and the loser is
  whichever was written second.
* **Merge into the existing file under a section heading**, rather than creating the colliding
  name. The instinct to create a properly capitalised new file is the failure. The convention is
  not worth a silent overwrite on the other machine.
* **Check before writing, because the authoring machine shows nothing.** There both files exist
  and everything looks correct. The collision appears only after a sync, as content that vanished
  with no diff and no error to attribute it to.
* **Check by hand on every path the hook does not see.** A write-time hook blocks a new file whose
  name differs from a sibling's in ASCII case. It does not see a shell redirect, a git operation,
  another tool, a new folder, or two spellings of one accented letter.

Failure-mode check: **does this folder already hold this name in another case or normalisation?**
