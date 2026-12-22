# Worked example: one incident → one rule → five instruction layers

This walks a single real correction all the way through `relearn`: the incident that
caused it, the one neutral rule file it becomes, and the five vendor instruction files
`relearn build` compiles it out to. Every emitted block below is **actual `relearn build`
output**, not a mock-up — see [Reproducing this](#reproducing-this) to regenerate it.

For the same rule travelling **between two installs** — published, taken, revised, refreshed
and forked — see [`worked-example-two-installs.md`](worked-example-two-installs.md).

## 1. The incident

While building `relearn` itself, two of the emitters ordered rules by their home-slug
*string*. Sorting `domain-rust` and `global` lexically puts `domain-rust` first (`'d' < 'g'`),
so the broadest layer landed in the middle of the file — an ordering nobody chose. It sat
undetected until two ordering tests were found asserting *opposite* orders. The lexical sort
was an alphabetical accident standing in for a decision, and it would have changed silently
the day a slug string changed.

The fix was an explicit `home_rank` (general → specific). The *correction* — the thing that
must outlive the session so the next engineer does not re-derive it — is the rule below.

## 2. The rule (the one neutral source)

One file, `rules/order-by-explicit-rank.md`: TOML front-matter carrying the rule's identity,
home, provenance (the date and the triggering incident), and status, followed by an
imperative markdown body.
The block below is a copy of that file, and the file is the source: `tests/doc_samples.rs`
fails if the two diverge.

````toml
+++
tag = "R:order-by-explicit-rank"
title = "Order by an explicit rank, not an incidental string sort"
error_class = "Deriving a meaningful order from an incidental lexical sort, so the order is an alphabetical accident rather than a stated intent"
home = { kind = "project", path = "relearn" }
created = "2026-08-13"
origin = "mined"
status = { kind = "active" }
incident = "relearn (2026-08-13): the copilot and AGENTS.md emitters ordered rules by home slug string, which sorts domain-rust before global ('d' < 'g') -- putting the broadest layer in the middle by accident and leaving two ordering tests asserting opposite orders. Caught in integration review; fixed with an explicit home_rank (global -> domain -> project)."
+++

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**
````

`relearn` refuses to accept a rule without that provenance: a rule that cannot say where it
came from cannot be audited, and an unauditable rule library becomes the sediment the tool
exists to fight.

## 3. The five instruction layers (`relearn build`)

This rule's home is a **project** layer, so it compiles out to all five targets — including
the Claude project layer at `.claude/rules/<home-slug>.md`, which carries that home's rules
only. (That target wrote to the repository-root `CLAUDE.md` until 2026-08-22; the path is now
derived from the rule's `Home` so it cannot collide with a hand-authored charter — see the
ARCHITECTURE decisions log.) Each emitted file carries a
generated-by header naming its source rule(s) and a `sha256` of the body; `relearn build`
refuses to overwrite any file lacking that marker, and `relearn verify` reports any that
drifted from it.

### Claude skill — `skills/project-relearn/SKILL.md`

One skill **per home layer** (not per rule), so the always-resident skill metadata stays
bounded. The YAML `description` aggregates the home's rules for trigger coverage.

````markdown
---
name: project-relearn
description: "Engineering discipline for the relearn repository. Covers: order by explicit rank"
---

# project: relearn rules

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

<!-- relearn:generated v0.1.0 sha256=08b0bb81fc4eb3002ca22c9576eea68f2a7fc4141584411ea8593b226cd955d9 rules=R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
````

### Cursor rule — `.cursor/rules/order-by-explicit-rank.mdc`

One `.mdc` per rule. `globs`/`alwaysApply` are **derived from the rule's `Home`**, never
carried on the rule: a project rule applies across its tree, so `alwaysApply: true` with no
globs. The filename is the colon-free tag body.

````markdown
---
description: Order by an explicit rank, not an incidental string sort (Deriving a meaningful order from an incidental lexical sort, so the order is an alphabetical accident rather than a stated intent)
globs: 
alwaysApply: true
---

# Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

<!-- relearn:generated v0.1.0 sha256=251766d738a371c904b5a783a958a41c6296a4c517763cf8c329430862f18e26 rules=R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
````

### GitHub Copilot — `.github/copilot-instructions.md`

A single concatenated instructions file (here, one rule).

````markdown
# Copilot instructions

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

<!-- relearn:generated v0.1.0 sha256=a37d35855ee4eb8022857190f5d1d0dfd2b7f8e2334fd7411874a5444d1244ee rules=R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
````

### `AGENTS.md` (cross-assistant convention)

````markdown
# Agent instructions

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

<!-- relearn:generated v0.1.0 sha256=ead8f480148661a1a102002e36b9fb60d4341b54db3e74926928264f4beef429 rules=R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
````

### Claude project layer — `.claude/rules/project-relearn.md` (that home's rules only)

````markdown
# Project rules

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

<!-- relearn:generated v0.1.0 sha256=656a7b5b83e0fd14c8ea5b5b8ed780e41114ec425a8f7e53179af544162371b2 rules=R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
````

## The loop this closes

The correction was made once, written once, and now travels to every assistant the team uses
— Claude, Cursor, Copilot, any tool that reads `AGENTS.md`, and the project's own Claude layer
— from a single audited source. When the rule graduates to a stronger control (a lint, a
commit hook, a type), its status changes in the one file and the change propagates on the next
build; when it is retired, `relearn` stops emitting it so no assistant is left instructing
withdrawn guidance. That is the governance loop: **persist or perish**, and **one home per
rule**.

## Reproducing this

Every block above is real output, and `tests/worked_example.rs` runs these commands and fails
if any block differs from what they write. To regenerate it from a checkout:

```sh
mkdir -p /tmp/one-rule && cp rules/order-by-explicit-rank.md /tmp/one-rule/
relearn build --rules /tmp/one-rule --out /tmp/example --rules-layer project=relearn
relearn verify --rules /tmp/one-rule --out /tmp/example --rules-layer project=relearn   # exit 0
```

`--rules-layer project=relearn` names the project whose Claude layer is written. Without it the
layer is named for the `--out` directory, `example`, which homes no rule, and the build writes
four files rather than five.

(The `sha256` in each header is a hash of that file's body, so the values above are stable as
long as the rule body and the emitters are unchanged. The skill's `description` changed format
after this example was first written, which is how its block went stale unnoticed.)
