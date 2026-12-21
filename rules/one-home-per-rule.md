+++
tag = "R:one-home-per-rule"
title = "One home per rule; every other copy is a reference or is generated"
error_class = "Keeping the same rule, fact or index as an original in more than one place, so a correction to one copy silently leaves the others read as authoritative"
home = { kind = "global" }
created = "2026-09-19"
origin = "mined"
status = { kind = "active" }
incident = "2026-07-22, the elevation of a configuration directory to a governed repository. The same instruction layer was found to exist in three places at once: the live directory, a second checkout kept \"for reference\", and a backup tree. 1.85 GB was deleted and six memory files quarantined before one copy could be called the source. Nothing had announced the fork, because nothing could: each copy was individually well-formed, and the only evidence of duplication was that a correction applied to one of them did not show up in a session reading another. Recorded as \"P2, one home per rule\" in a framework document, cited by tag in six places since, and defined nowhere -- the rule governing the library was the one rule the library did not contain. Written down 2026-09-19 after the class recurred in a new shape that the original framing would not have caught: a transcript miner held a hand-written list of WHICH RULES EXIST beside the corpus that defines them, drifted to 23 rows against 84 with nothing failing, and five rules a deterministic hook already held were invisible to the quarterly review that decides what gets retired. The second home was not a copy of the rules; it was a copy of the INDEX, which is why reading either one looked correct."

[[detector]]
name = "one-home-paragraph"
engine = "duplicate-paragraph"
min_bytes = 160
files = ["**/*.md"]
exclude = ["**/skills/**/SKILL.md", "**/.claude/rules/**", "**/.cursor/rules/**", "**/.github/copilot-instructions.md", "**/AGENTS.md"]
events = ["repository-gate"]
action = "warn"
message = "The same paragraph is an original in two files, so a change to it must be made twice. Keep one, and make the other a reference to it or a generated copy. A generated copy is not a second home; relearn's own emission paths are excluded for that reason."

[[detector.fixture]]
records = ["docs/deploy.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once.", "README.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once."]
expect = "hit"

[[detector.fixture]]
records = ["docs/deploy.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once.", "docs/deploy.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once.", "README.md\tSee docs/deploy.md for the release checklist, which is kept in that one file and nowhere else, so this document links to it rather than copying the steps out.", "README.md\tLicensed under the terms in LICENSE.", "docs/deploy.md\tLicensed under the terms in LICENSE."]
expect = "clean"

[[detector.fixture]]
records = ["docs/deploy.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once.", "skills/release/SKILL.md\tThe release checklist lives in one place only, and every other document that needs it links there instead of restating the steps, so a change to the checklist is made exactly once."]
expect = "clean"
+++

Every rule, fact or definition has exactly one home. Every other place that needs it holds a
**reference or a generated copy**, never a second original. The stale copy of a body
eventually contradicts the source. The stale copy of an index is a strict subset that reads as
correct and contradicts nothing.

```text
Fork:       docs/deploy.md and README.md each hold the release checklist's steps
Reference:  README.md says "see docs/deploy.md" and holds none of the steps
```

* **Count the places you would have to edit.** Ask "if this changed, how many places would I
  edit?", not "are these files identical?". More than one is a fork already, whether or not the
  copies have drifted yet. Drift makes a fork visible; it never makes it a fork.
* **Treat an index as a second home.** A list of what exists (which rules, files, tests or
  hooks) read beside the thing that defines them duplicates the most load-bearing fact in the
  system. It fails silently, where a duplicated body does not.
* **Ask of any list what it would look like out of date.** Two copies of a rule's text
  eventually contradict each other, and someone notices. Two copies of an index never
  contradict: every entry in the stale one is correct, and the reader sees a coherent, smaller
  world. If the answer is "exactly like this, only shorter", nothing tells you which one you are
  reading.
* **Derive the copy; do not synchronise it.** A generated copy is not a second home: it has a
  stated source, it can be regenerated, and it is safe to delete. A synchronised copy is a
  second home with a chore attached, and the chore is what stops being done.
* **Give a consumer a way to ask, not a copy to keep.** It then reads the data from its one
  home.
* **If a second original is unavoidable, mark it at both sites.** Name the authoritative one,
  and give the copy a check that fails when it diverges. That is worse than one home, and much
  better than two that both look right.

Failure-mode check, before adding any list, table, registry or inventory: **does something
else already know this, and can I read it from there instead?**

`[R:doc-currency]` is the downstream half: when the source moves, its descriptions move in the
same change. This rule is upstream of it, and asks why a second description existed to go stale.
