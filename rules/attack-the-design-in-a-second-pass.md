+++
tag = "R:attack-the-design-in-a-second-pass"
title = "Attack the design in a separate pass, and build nothing in it"
error_class = "Reviewing a design in the pass that produced it, so the review inherits the assumptions it should test, and the component ships on its author's confidence with failure modes unwalked and the simpler alternative never weighed"
home = { kind = "domain", name = "low-latency" }
applies_to = ["rust", "java"]
created = "2026-09-14"
origin = "codified"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: ported 2026-09-14 from the 'After building any component' section of ~/.claude/CLAUDE.md, which states it in prose, carries no tag, and calls the pass mandatory for anything touching latency-sensitive systems -- a mandate that could reach no instruction layer but the one hand-maintained file, and that no rule could cite. Surfaced in the same review as its sibling `[R:answer-the-requirement-at-its-layer]`, ahead of Chronicle Queue and Aeron work, when the rust domain was found to hold eighteen general design rules and nothing about latency."
published_incident = "Codified from standing practice rather than mined from a failure. It was found by reviewing a domain library before starting latency-sensitive work: the practice was called mandatory for exactly that kind of work and sat untagged in a single hand-maintained instruction file, so it could reach no other tool and no other rule could cite it. The practice: the pass that produced a design cannot review it, because the review inherits the assumptions it exists to test -- so the critique is a separate pass that builds nothing, justifies the choice against the simpler alternative, and walks the failure modes out loud."

[[recurrence]]
date = "2026-09-14"
incident = "The rule's own porting session, within the hour. Two verification steps were taken as evidence without a second look: `cargo install --quiet` into a directory already holding a four-month-old binary printed nothing, and the stale executable was read as a successful install; then a clean retry reported a 0.28-second build and produced a binary missing half the subcommands, which was very nearly recorded as a broken pin. Neither was checked by asking what the evidence would look like if the opposite were true -- which is what the separate pass is for. Both were instances of `[R:verdict-survives-the-channel]`, caught only by a third look."
+++

The pass that produced a design cannot review it. It carries every assumption that went into the
design, including the ones nobody stated. It reads the output as confirmation, because
confirmation is what it was optimising for. A review folded into the build is not a weak review.
It is the build, wearing a different label.

```text
Evidence:  the install command exited zero and printed nothing
Read as:   a successful install
Opposite:  the old binary was already there, and nothing was rebuilt
```

* **When a component is finished, do a second pass whose only job is to attack it.** Build
  nothing in that pass. Separate it from the build in time and in intent, and give it the four
  jobs below.
* **Justify the choice against the simpler alternative that was not taken.** Ask "why not the
  obvious thing", not "is this good". If the obvious thing was never considered, that is the
  finding.
* **Walk the failure modes out loud.** Under what configuration does this do the thing it was
  chosen to prevent? What does it do under saturation, on a cold cache, on the first message
  after an idle period, and when the peer is slow rather than absent?
* **Prove the stated constraint; do not restate it.** "It does not perturb the isolated cores" is
  a claim. The affinity mask, the thread inventory and the measurement are the proof.
  `[R:answer-the-requirement-at-its-layer]` is what this pass is usually checking.
* **Ask what the evidence would look like if the opposite were true.** An artefact that exists, a
  command that exited zero and a test that passed are all compatible with the work never having
  happened. That is `[R:verdict-survives-the-channel]`, and it is the single most common thing
  this pass catches.
* **Make the pass mandatory for anything latency-sensitive.** There the failure does not announce
  itself. A design that perturbs a neighbouring core, allocates on a send path, or faults a page
  under load still passes every functional test. The cost appears as unexplained tail latency
  somewhere else entirely. Somebody who was not there meets it days later, and can attribute it
  to nothing.

Failure-mode check: **did a separate pass that built nothing walk the failure modes, justify the
choice against the simpler alternative, and ask what the evidence would show if the opposite were
true?**
