---
name: project-relearn
description: "Engineering discipline for the relearn repository. Covers: generate guards unversioned; order by explicit rank; a rule is example actions and check"
---

# project: relearn rules

## Write a rule as an example, bold actions and one check question [R:a-rule-is-example-actions-and-check]

> Partly enforced by test:tests/house_form.rs::every_rule_not_exempted_reads_as_the_house_form (a bullet opening in bold, and a closing Failure-mode check whose bold text is a question, in every emitted rule not on its shrinking exemption list); the 53 rules still on that list, by tag; whether an example exists where one could, and comes first; whether the title states the claim and the error class names one mistake; whether the bold text is the action and the relations come last is held by this instruction alone.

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

A generator that writes into a directory shared with hand-authored files must never overwrite a file it did not itself generate. Stamp every generated file with a marker the generator can recognise on the next run, refuse to overwrite any target lacking it, and make the check all-or-nothing: abort the whole write before touching disk if any target is unversioned, rather than leave a half-generated tree. A dropped rule is a lost correction; a clobbered human file is a lost correction the tool itself destroyed.

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

When output has a meaningful order, derive it from an explicit rank that states the intent (general to specific, most to least severe), not from an incidental lexical sort of some string field. An alphabetical accident is not an ordering decision, and it changes silently the day the underlying strings change.

<!-- relearn:generated v0.1.0 sha256=c84c5321f0f1a51d9684ec84a77cf4ebb8c375ff46382a34017ebd363ed63b36 rules=R:a-rule-is-example-actions-and-check,R:generate-guards-unversioned,R:order-by-explicit-rank -- DO NOT EDIT; regenerate with `relearn build` -->
