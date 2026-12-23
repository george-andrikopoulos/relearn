+++
tag = "R:price-every-dependency"
title = "Every dependency is priced in the decisions log, and so is every dependency refused"
error_class = "Adding a dependency, or refusing one, without an entry in the decisions log, so a refused crate looks like one nobody considered and the next session adds it"
home = { kind = "global" }
created = "2026-09-12"
origin = "codified"
status = { kind = "partial", by = "test:tests/dependencies.rs + pack-test:dependency-has-a-reason", uncovered = "every repository but this one, and a dependency refused, which leaves no artefact", date = "2026-11-02" }
incident = "Codification-dated, not single-incident: written 2026-09-12 out of a design conversation, not out of a failure that cost something. The anchoring observation was measured in the relearn repository the same day. Nine dependencies in the manifest -- six under [dependencies] (toml, serde, clap, thiserror, anyhow, sha2) and three under [dev-dependencies] (proptest, tempfile, trybuild) -- against the ARCHITECTURE decisions log, in which three of the nine names appear at all and exactly one appears as a crate choice: `toml`, and that entry prices a format decision (TOML front-matter, `+++` delimiters) for which the crate's maintenance is the stated reason. `serde` occurs only as the `#[serde(default)]` attribute in a later entry and as the rejected `serde_yaml` in the first; `sha2` occurs only inside another decision's rejected alternative. No dev-dependency appears anywhere in the log, and no entry lists writing the thing by hand among the alternatives refused. The sibling repository Design-Architecture-Tool, whose `printpdf` entry is the worked example of feature-flag pricing, was not reachable from this machine, so the pair is measured from this repository alone."
published_incident = "Codified out of a design conversation rather than a failure that cost something. The anchoring measurement was taken before the rule was written: of nine dependencies in one project's manifests, exactly one was named in the decisions log, and that one only incidentally as the reason for a format choice. The practice: a dependency is priced in the log before it is used — what it buys, what was rejected — because the alternative is a manifest nobody can account for and a refusal nobody recorded. The refusing half has no artefact and therefore no gate; it stays with the person who refused."
+++

A crate arrives as one line in a manifest. It brings no design discussion and no diff worth
reading, and nothing about it looks like a choice. The entry in the decisions log is what makes
it one. A refusal leaves even less behind.

```text
Manifest:       nine dependencies
Decisions log:  one named, and that one only as the reason for a format choice
```

* **Give every dependency an entry in the decisions log.** Say what it is for, why this one, and
  what was refused.
* **List writing it yourself among the refused, with a rough size**, whenever that was a live
  option. It usually was.
* **Give a decision not to take a dependency an entry too.** That is the half which disappears.
  Forty lines written by hand in place of a crate leave no manifest line and no lockfile churn.
  A later reader has nothing to trip over. The refusal exists only in the head of whoever made
  it. So the next session proposes the same crate, nobody can tell it was already priced and
  declined, and in it goes. From the outside, a refused dependency and one nobody considered
  look identical. Only a deliberate entry tells them apart.
* **Expect an assistant to propose the crate, and write the refusal down on purpose.** The rule
  is sharper with an assistant than without one, because reaching for a crate is what the
  training data does. Asked to parse a date, hash a string or retry a request, an assistant
  proposes a dependency before it proposes twenty lines. Published code overwhelmingly takes the
  dependency. Nothing else records the refusal, so it is the option you must write down.
* **Price the feature flags.** Put `default-features = false` in the entry with its reason: what
  the default set drags in, and why that tree is not wanted. A crate taken with its defaults off
  is a different dependency from the same crate taken whole. An entry that does not say which one
  was taken has priced nothing.
* **Say whether the dependency is dev-only.** Dev-only is part of the price, and it lowers it. An
  entry that can say *nothing shipped depends on this* is materially different from one that
  cannot. The blast radius is a build machine rather than every user. The bar the alternatives
  had to clear was lower because of it.
* **Point the manifest comment at the entry, and keep the reasoning in the log.** A one-line
  purpose beside the dependency is worth having, because that is where a reader meets it. It says
  what the dependency is for and where the decision lives. Standalone reasoning in a manifest
  comment is a second home for the rationale, and two homes drift. The comment is trimmed, the
  log is appended to, and neither reader can tell which one is current.
* **Record the entry when you add the dependency**, while the alternatives are still in mind.
  Reconstructed later, the rejected list is always the flattering one.
* **Read a gate on taken dependencies as covering only those.** The asymmetry is real; state it
  rather than paper over it. A gate can parse every manifest and fail when a dependency is not
  named in the log. That half, the dependencies **taken**, is mechanisable and cheap. Nothing
  mechanical can check the dependencies **refused**: there is no artefact to compare the log
  against. That is exactly why this half goes missing. There the human reader is the only
  detector. Never count a gate on the first half as covering the second.

Failure-mode check: **from the log alone, could a later reader tell a refused crate from one
nobody considered?**

`[R:decisions-log-records-rejected-alternatives]` makes the same observation about a reconstructed
rejected list. This rule is its sibling, not its replacement. That rule requires a decision
already recognised as a decision to carry its why and its refusals. This one says a dependency
is such a decision despite arriving as a manifest line, and that choosing to take none is another.
