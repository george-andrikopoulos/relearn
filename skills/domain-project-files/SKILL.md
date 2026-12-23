---
name: domain-project-files
description: "Engineering discipline for working in project-files. Covers: claude md recreates the project; decisions log records rejected alternatives; definition of done every change; features ledger names its artefact; five files no more"
---

# domain: project-files rules

## The project charter is written to the recreation standard [R:claude-md-recreates-the-project]

> Partly held by pack-test:charter-has-its-parts + pack-test:doc-command-exists where the controls pack is installed; whether each reason is the real one, and whether every decision is there is held by this instruction alone, and without the pack so is the whole rule.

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

## The decisions log records the why and what was rejected, append-only [R:decisions-log-records-rejected-alternatives]

> Partly held by pack-test:decision-names-what-it-rejected where the controls pack is installed; whether the alternative was a real one, and whether every decision was written down is held by this instruction alone, and without the pack so is the whole rule.

Keep an append-only decisions log in the architecture document. Each entry records what was
known when the decision was made.

```text
Date:      <the day it was decided>
Decision:  <what was chosen>
Why:       <the reason, as known that day>
Rejected:  <each alternative considered, and why it lost>
```

* **Give every entry a date, the decision, the why and the alternatives rejected.**
* **Append a new entry; never rewrite an old one to match what was later believed.** The value of
  the log is that it records what was known at the time.
* **Write down the rejected alternatives.** They are the half that gets dropped, and the half
  that pays. A decision with its reason tells the next reader why this path was taken. The
  rejected list tells them why *their* idea was not, and that is the question they actually have.
  Without it, the obvious alternative is re-proposed on a cycle set by staff turnover. Each round
  costs the same argument, with less context than the last.
* **Record the reason for the structure.** Anonymous structure accumulates as sediment. Given a
  module boundary with no recorded reason, a reader must treat it as sacred or as arbitrary.
  Neither is true.
* **Write the entry when the decision is made**, while the alternatives are still in mind.
  Reconstructed later, the rejected list is always the flattering one.
* **Record the decision that surprised you most**, not the one that was easiest to write down.

Failure-mode check: **does this entry say what was rejected, and why?**

`[R:claude-md-recreates-the-project]` applies the same discipline to the charter: what a future
reader cannot reconstruct is exactly what must be written.

## The definition of done runs on every change, and skips are declared [R:definition-of-done-every-change]

> Partly held by pack-test:change-ships-with-its-record + pack-test:closed-item-names-its-artefact where the controls pack is installed; whether the tests and documents that came with the change say the right thing is held by this instruction alone, and without the pack so is the whole rule.

A change is done only when five checks pass, in order:

1. **Ship the code and its enforcing artefact together.** The type, property or test that locks
   the new behaviour goes in the same change. Never defer it to "tests later". Later is a
   different change, made by someone with less context, competing against new work.
2. **Run the regression pass.** Re-read the behaviour contract, and *run* the enforcing artefacts
   of every feature this change could plausibly touch. A fix that breaks another documented
   feature is not a fix. This check makes the contract protective rather than descriptive.
3. **Update the contract**: a new entry with its artefact, or an existing entry's artefact
   revised.
4. **Sync the charter and the architecture.** Ask explicitly whether the charter could still
   recreate the project, and whether the architecture still describes it. Append any decision
   made to the log, with its why.
5. **Update the open-work list**: clear the done items, and add the work you discovered.

* **State the five results at the end of the task, briefly.** The statement is not ceremony. It
  makes a skipped check visible to the person who can price the skip.
* **When a request conflicts with the discipline, do the request, then declare the skips.** Asked
  to *just patch it quickly*, do the patch. Then say which checks were skipped, and what exposure
  that creates. Never drop the discipline silently, and never block the user with process. The
  skip is the user's call to make. Concealing that it happened is not.
* **Declare a check that does not apply.** Checks 1 and 2 do not apply to every change, and saying
  so is part of doing them. A documentation-only change has no enforcing artefact to ship.
  Declaring a check inapplicable is honest. Quietly omitting it and reporting five greens is the
  failure this rule names.

Failure-mode check: **does the closing statement give all five results, with each skip and each
inapplicable check named?**

## Every feature-ledger entry names the artefact that enforces it, or declares itself exposed [R:features-ledger-names-its-artefact]

> Partly held by pack-test:ledger-artefact-is-real where the controls pack is installed; whether every feature has a row, and whether its artefact can see the failure is held by this instruction alone, and without the pack so is the whole rule.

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

## A project carries five standing documents, and resists a sixth [R:five-files-no-more]

> Partly enforced by gate:five-root-documents; documents sprawling below the root, documents not named .md, and every repository that does not run the gate is held by this instruction alone.

A project keeps exactly five standing documents, each with one job:

- `CLAUDE.md`: the recreation standard. Purpose, design decisions with their *why*, invariants,
  build and test commands.
- `ARCHITECTURE.md`: modules, data flow, perimeter, and an append-only decisions log.
- `FEATURES.md`: the regression ledger, every entry naming the artefact that enforces it.
- `TODO.md`: open work, including every unenforced gap the ledger declares.
- `README.md`: the public face, and the only one of the five written for outsiders.

* **Write the other four for the maintainer and the machine.**
* **Resist the sixth.** Every resident document taxes attention on the others. The documents
  that matter most pay the tax, because they are the longest.
* **Put new standing knowledge into one of the five**, or into a domain rule if it generalises
  past this project. Never put it into a new file, however tidy creating one feels at the time.
* **Kill the two failure classes the set exists for: staleness and unenforced guarantees.**
  A file that claims completeness and has drifted is a confident lie. Confident stale context is read and acted on. A documented feature
  with no executable check is shipped, and is inert. Both are worse than no document at all,
  because both stop people looking.
* **Reference domain rules from the project layer; never duplicate them into it.** A rule stated
  in two places forks and rots, and the copy is always the one someone reads.

Failure-mode check: **does this new knowledge fit into one of the five, or into a domain rule,
before it gets a file of its own?**

<!-- relearn:generated v0.8.0 sha256=3b0087d94a8099256ac940c4e0d2442149e93047940ff55bb7adca2617663575 rules=R:claude-md-recreates-the-project,R:decisions-log-records-rejected-alternatives,R:definition-of-done-every-change,R:features-ledger-names-its-artefact,R:five-files-no-more -- DO NOT EDIT; regenerate with `relearn build` -->
