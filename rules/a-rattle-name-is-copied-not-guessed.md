+++
tag = "R:a-rattle-name-is-copied-not-guessed"
title = "Read the skill in the pinned checkout and copy names from the build's output: Rattle is not Rust, and AnTT is not Lean or Agda"
error_class = "Writing Rattle or AnTT from Rust, Lean or Agda habit, or from a model's memory of a language younger than its training data -- inventing lemma names, goal names, attributes and clause syntax that look right, then spending runs repairing spelling instead of proof, or searching the tree for a generated module that has no file"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), the root agent instructions, skills/rattle/SKILL.md and skills/antt/SKILL.md -- read 2026-12-21"
status = { kind = "partial", by = "compiler:the prover", uncovered = "whether a name was looked up before it cost a build", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The repository's own agent instructions open by saying that neither language is Rust, Lean or Agda, and that the matching skill is to be read first. This rule leads because every other rule in the set names syntax a reader would otherwise guess."
+++

Rattle looks like Rust, and its contracts look like Agda. Both resemblances mislead, and no
assistant should be assumed to know either language from training: it was released on
2026-12-17.

* **Read before writing**, from the checkout the project is pinned to, so the text matches the
  compiler: `skills/rattle/SKILL.md` for `.rt` files, contracts and proofs,
  `skills/antt/SKILL.md` for `.antt` files, and `rattle/docs/GUIDE.md` once.
* **Copy goal and fact names from the build's output.** They are made from the code's shape: a
  loop over `while n > i` is `loop-n`, and a repeated name gains `-2`. Renaming a variable
  renames goals. A label (`'scan: while`) and a named clause (`ensures hit { .. }`) give names
  that survive an edit.
* **Do not search for `needs`, `given`, `goals`, `contracts` or `types`.** They are generated and
  no file holds their text. A deliberately wrong field, `record { zzz = tt }`, makes the error
  list the real ones.
* **Search for a lemma before proving one, and never cite one unseen.** `grep -R` over
  `antt/lib` and `rattle/library/*/specs`, or read `skills/rattle/references/lemmas.md`.
* **An `.antt` file imports nothing by itself**, not even `ℕ`, `≡` or `<`. A missing import is the
  most common error, and says nothing about the proof.
* **Blog posts and unofficial guides are not the reference.** Where one disagrees with the pinned
  checkout, the checkout is right (`[R:check-the-claim-you-inherit]`).

Failure-mode check, for each name just written: **which file in the checkout, or which line of
the last build's output, did it come from?**
