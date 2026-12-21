+++
tag = "R:a-requirement-says-must"
title = "State a requirement as a command or with must, never with should"
error_class = "Writing a requirement with should, will or please, so the reader cannot tell whether it is required, and may treat it as optional"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "Google developer documentation style guide, Word list (should, will, can, simple, easy), Procedures and Tone -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. The rule bodies use should 21 times. Google's word list says of should: generally avoid, it is ambiguous by definition."
+++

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
