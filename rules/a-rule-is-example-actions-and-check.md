+++
tag = "R:a-rule-is-example-actions-and-check"
title = "Write a rule as an example, bold actions and one check question"
error_class = "Writing a rule as an essay, so its action is buried in argument and the reader acts on what it remembers rather than on what the rule says"
home = { kind = "project", path = "relearn" }
created = "2026-12-21"
origin = "codified"
source = "This library's house form: the SQL, shell, JavaScript, Go and pyo3 sets in rules/ at commit 20920cc -- read 2026-12-21"
status = { kind = "partial", by = "test:tests/house_form.rs::every_rule_not_exempted_reads_as_the_house_form (a bullet opening in bold, and a closing Failure-mode check whose bold text is a question, in every emitted rule not on its shrinking exemption list)", uncovered = "the 53 rules still on that list, by tag; whether an example exists where one could, and comes first; whether the title states the claim and the error class names one mistake; whether the bold text is the action and the relations come last", date = "2026-12-21" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. Every SQL, shell, JavaScript, Go and pyo3 rule has action bullets and a failure-mode check. Of the 33 global rules, none has action bullets and 13 have a check; of the 19 Rust rules, none and 1; of the 5 project-files rules, none and none."
+++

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
