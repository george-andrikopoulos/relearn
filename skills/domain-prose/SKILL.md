---
name: domain-prose
description: "Engineering discipline for working in prose. Covers: an example carries the claim; the action comes before the reason; a condition comes before its instruction; a requirement says must; one idea per sentence; say what to do; the verb names the action"
---

# domain: prose rules

## Put the condition, goal or place before the instruction it governs [R:a-condition-comes-before-its-instruction]

> Partly held by lint:vale:House.ConditionFirst where the controls pack is installed; whether a condition that comes in a later sentence, or after an unlisted verb, is put first is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Google developer documentation style guide, Sentence structure and Procedures; digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Avoid exceptions to exceptions -- read 2026-12-21.

```text
Before: Click Delete if you want to delete the entire document.
After:  To delete the entire document, click Delete.

Before: Add the feature flag in Cargo.toml.
After:  In Cargo.toml, add the feature flag.
```

* **Put the "if", "when" or "to" clause first.** A reader it does not concern can then skip the
  instruction.
* **Put the place before the action**: the file, the screen or the shell, then what to do there.
* **One condition per instruction.** An exception that contains an exception is a double negative in
  disguise: write two instructions, or a table with one row per case
  (`[R:say-what-to-do]`).

Failure-mode check: **can a reader this does not apply to tell that before acting on it?**

## State a requirement as a command or with must, never with should [R:a-requirement-says-must]

> Partly enforced by test:tests/house_form.rs::no_emitted_rule_hedges_a_requirement (should, please or simply used as a word in a title or the bold text of an action, in this corpus); a hedge anywhere else in a rule -- the body around the bold text, the error class, an example; the word will, and easy; and every instruction written outside this corpus, which is where the rule is mostly read is held by this instruction alone.

> Written down from Google developer documentation style guide, Word list (should, will, can, simple, easy), Procedures and Tone -- read 2026-12-21.

```text
Before: The helper should return the row count.
After:  Make the helper return the row count.     (or: The helper must return the row count.)

Before: Please simply run the migration first.
After:  Run the migration first.
```

* **Write a requirement as a command, or with "must".** Either one tells the reader there is no
  choice.
* **Use "can" only for a real choice**: permission, ability, or a step the reader may skip.
* **Drop "should".** It does not say whether the reader may skip the step.
* **Describe what happens in the present tense**, not with "will": "The build fails", not "The
  build will fail".
* **Leave out "please", "simply" and "easy".** They add no instruction, and "easy" tells a reader
  who is stuck that the fault is theirs.

Failure-mode check: **from the verb alone, can the reader tell whether this is required, allowed or
forbidden?**

## Show the claim in a short example that ran, before explaining it [R:an-example-carries-the-claim]

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use examples; Google developer documentation style guide, Code samples; and this library's house form, rules/ at commit 20920cc, where the shell and SQL examples were run before they were written -- read 2026-12-21.

```js
for (var i = 0; i < 3; i++) later.push(() => i);   // 3, 3, 3: one variable
for (let i = 0; i < 3; i++) later.push(() => i);   // 0, 1, 2: a new one each time
```

* **Show the smallest case that fails, and beside it the one that works.** Put the result on the
  line, as a comment.
* **Quote a result only if it ran**, and say on what. A result written from memory is what the
  writer expects, not what happens.
* **Introduce the example**: with the title, or a sentence just above it.
* **Mark what is left out with a comment in the language**, not with "..." or an ellipsis.
* **Keep its lines to 80 characters**, so it reads without scrolling.

Failure-mode check: **does the page show the case that fails, and did that case run?**

## Give each sentence one idea, and each paragraph one point [R:one-idea-per-sentence]

> Partly held by lint:vale:House.OneIdea where the controls pack is installed; whether a sentence of 30 words or less joins several ideas is held by this instruction alone, and without the pack so is the whole rule.

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Write short sentences, and Paragraphs; Google developer documentation style guide, Lists -- read 2026-12-21.

```text
Before: A check that is right, whose verdict arrives whole, and that changes nothing is read
        once out of novelty and never again -- and the condition it reports then degrades
        quietly behind a line of text that says it is degrading.                  (40 words)
After:  A correct check that changes nothing is read once, then ignored. Meanwhile the
        condition it reports gets worse.                                      (11 and 7 words)
```

* **Split at "and", "which", "so" and a dash.** Each is where one idea ends and the next begins.
  Make each part the subject of its own sentence.
* **Keep a paragraph under 150 words**, in three to eight sentences, and never over 250. These are
  the numbers in digital.gov's plain language guide.
* **Count ideas, not words.** A sentence that lists three short items reads fine. Length is a
  reason to look, not a verdict.
* **Turn parallel ideas into a list.** Number it when the order matters, use bullets when it does
  not, and introduce it with a full sentence.

Failure-mode check: **how many things does this sentence ask the reader to hold at once?**

## Say what to do, not only what to avoid [R:say-what-to-do]

> Partly held by lint:vale:House.SayWhatToDo where the controls pack is installed; whether a single negative hides what is allowed is held by this instruction alone, and without the pack so is the whole rule.

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use positive language, Avoid double negatives, and Avoid exceptions to exceptions -- read 2026-12-21.

```text
Before: Do not merge unless the build is not red.
After:  Merge only if the build is green.

Before: No fewer than two reviewers.
After:  At least two reviewers.
```

* **Lead with the action that is right.** A reader acts on what the sentence tells them to do. A
  negative leaves them to work out the positive.
* **Replace double negatives**: "at least" for "no fewer than", "only if" for "not ... unless".
* **Rewrite an exception to an exception** as separate positive cases, or as a table with one row per
  case.
* **Keep "never" for a hard line, and give the replacement beside it**: "Never splice a value into
  SQL; bind it." A rule about a mistake needs one negative. It rarely needs three.

Failure-mode check: **after one reading, can the reader say what to do, and not only what to avoid?**

## Put the action first and the reason after it [R:the-action-comes-before-the-reason]

> Written down from Google developer documentation style guide, Procedures; and this library's house form, the SQL, shell and JavaScript sets in rules/ at commit 20920cc -- read 2026-12-21.

```text
Before: Pages are supplied lazily, and the first write to each one traps into the kernel,
        so on a path with a deadline, write to every page at startup.
After:  At startup, write to every page the path will use. The first write to a page traps
        into the kernel, and on a path with a deadline that trap is the delay.
```

* **Open with what to do.** The first sentence of a step, an instruction or a reply is the action. A reader
  who stops there still knows what to do.
* **Give the reason next, in its own sentence.** Google's example: "Store the private key in a
  secure location. You need it later."
* **In a rule, the title and the bold text carry the actions.** The body may open with a
  sentence or two about the behaviour. The reader has already met the action, in the title.
* **Put a condition before the action** when it decides whether the action applies
  (`[R:a-condition-comes-before-its-instruction]`). It is the one thing that goes first.

Failure-mode check: **if the reader stops after the first sentence, do they know what to do?**

## Make the actor the subject and the action the verb [R:the-verb-names-the-action]

> Partly held by lint:vale:House.NamesWhoActs + lint:vale:House.VerbNamesAction where the controls pack is installed; whether a passive outside a requirement, or a noun with an unlisted verb, hides who does what is held by this instruction alone, and without the pack so is the whole rule.

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use the active voice, Avoid hidden verbs, and Use the present tense; Google developer documentation style guide, Voice -- read 2026-12-21.

```text
Before: Verification of the allowlist is performed by the end-to-end tests.
After:  The end-to-end tests verify the allowlist.

Before: A decision must be made about the retry budget before deployment.
After:  Before you deploy, decide the retry budget.
```

* **Make the one who acts the subject**, and what they do the verb. In an instruction the subject
  is the reader, so write the command.
* **Turn hidden verbs back into verbs**: "make a decision" is "decide", "perform validation of" is
  "validate", "conduct an analysis of" is "analyse".
* **Write in the present tense** unless accuracy needs another.
* **Use the passive when the actor does not matter**: to put the object first ("The file is saved."),
  or when nobody needs to know who acted ("The database was purged in January.").

Failure-mode check: **who does what in this sentence, and are they its subject and its verb?**

<!-- relearn:generated v0.8.1 sha256=bcdb27c35e5e007abb8e9d59bcc850d8a1a808f2d8194e241c08da41bc4f9d78 rules=R:a-condition-comes-before-its-instruction,R:a-requirement-says-must,R:an-example-carries-the-claim,R:one-idea-per-sentence,R:say-what-to-do,R:the-action-comes-before-the-reason,R:the-verb-names-the-action -- DO NOT EDIT; regenerate with `relearn build` -->
