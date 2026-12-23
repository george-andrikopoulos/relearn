+++
tag = "R:the-verb-names-the-action"
title = "Make the actor the subject and the action the verb"
error_class = "Hiding the action in a noun or the actor in a passive, so the sentence does not say who must do what"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use the active voice, Avoid hidden verbs, and Use the present tense; Google developer documentation style guide, Voice -- read 2026-12-21"
status = { kind = "partial", by = "lint:vale:House.NamesWhoActs + lint:vale:House.VerbNamesAction", uncovered = "whether a passive outside a requirement, or a noun with an unlisted verb, hides who does what", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. The plain-language guide states the reason: active voice makes it clear who should do what."
+++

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
