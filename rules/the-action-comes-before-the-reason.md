+++
tag = "R:the-action-comes-before-the-reason"
title = "Put the action first and the reason after it"
error_class = "Opening an instruction with its background, so the reader meets the reasons before the action, and a reader who stops early never learns what to do"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "Google developer documentation style guide, Procedures; and this library's house form, the SQL, shell and JavaScript sets in rules/ at commit 20920cc -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. None of the 33 global and 19 Rust rules gives its actions as bold bullets; every SQL, shell and JavaScript rule does."
+++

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
