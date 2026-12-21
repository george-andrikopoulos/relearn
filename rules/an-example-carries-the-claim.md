+++
tag = "R:an-example-carries-the-claim"
title = "Show the claim in a short example that ran, before explaining it"
error_class = "Explaining a behaviour in the abstract when a short example would show it, so the reader must imagine the case the writer meant, and imagines another"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use examples; Google developer documentation style guide, Code samples; and this library's house form, rules/ at commit 20920cc, where the shell and SQL examples were run before they were written -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. 21 of 26 JavaScript, 16 of 18 shell and 11 of 18 SQL rules carry a code example; none of the 33 global rules does."
+++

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
