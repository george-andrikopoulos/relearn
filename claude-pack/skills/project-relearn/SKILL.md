---
name: project-relearn
description: "Engineering discipline for the relearn repository. Covers: a rule is example actions and check; generate guards unversioned; order by explicit rank"
---

# project: relearn rules

## Write a rule as an example, bold actions and one check question [R:a-rule-is-example-actions-and-check]

> Partly enforced by test:tests/house_form.rs::every_emitted_rule_reads_as_the_house_form (a bullet opening in bold, and a closing Failure-mode check whose bold text is a question, in every emitted rule); whether an example exists where one could, and comes first; whether the title states the claim and the error class names one mistake; whether the bold text is the action and the relations come last is held by this instruction alone.

> Written down from This library's house form: the SQL, shell, JavaScript, Go and pyo3 sets in rules/ at commit 20920cc -- read 2026-12-21.

```text
<front matter: the title is the claim; the error class is the mistake>

<a sentence or two stating the behaviour>

<an example that ran, where the rule has one>

* **The action, in bold.** One or two sentences of why.
* **The next action.** ...

Failure-mode check: **one question the reader can ask of their own work?**

<how this rule relates to others, one line each>
```

* **State the claim in the title**, as a sentence. The tag is its short name.
* **Name one mistake in the error class**, in one sentence: what the reader does, and what it
  causes. The explanation goes in the body.
* **Open the body with a sentence or two stating the behaviour, then an example** where one
  exists (`[R:an-example-carries-the-claim]`).
* **Give one action per bullet, opening with the action in bold**
  (`[R:the-action-comes-before-the-reason]`).
* **End with "Failure-mode check:"** and one bold question.
* **Put relations to other rules last**, one line each. Cite a rule; do not restate it
  (`[R:one-home-per-rule]`).
* **Write the sentences to the prose rules**: `[R:one-idea-per-sentence]`, `[R:say-what-to-do]`,
  `[R:the-verb-names-the-action]`, `[R:a-requirement-says-must]`.

Failure-mode check: **can a reader act on this rule from its title and its bold text alone?**

## A generator never overwrites content it did not generate [R:generate-guards-unversioned]

> Partly enforced by test:refuses_to_clobber_a_file_lacking_the_marker, and by type:house_types::Plan + lint:clippy::disallowed_methods[std::fs::write] where the controls pack is installed; whether a generator that is a script, or in another language, checks the marker before it writes is held by this instruction alone.

A generator that writes into a directory shared with hand-authored files must never overwrite a file it
did not itself generate.

* **Stamp every generated file with a marker** the generator can recognise on its next run.
* **Refuse to overwrite any target that lacks the marker.**
* **Check every target before writing any.** If one is unmarked, abort the whole write before touching
  disk, rather than leave a half-generated tree.

A dropped rule is a lost correction. A clobbered human file is a lost correction the tool itself
destroyed.

Failure-mode check: **if a person had written a file at this path by hand, what would this run do to
it?**

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

> Partly enforced by test:home_rank_orders_general_before_specific + test:pokes_are_ordered_by_rank_then_tag; an order that a new emitter, report or script gives its own output is held by this instruction alone.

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

<!-- relearn:generated v0.8.1 sha256=fef01a1e0748a11d25b7b5fd3b470c88d46e7b4392718dd66edc3004fda5aedc rules=R:a-rule-is-example-actions-and-check,R:generate-guards-unversioned,R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
