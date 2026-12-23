+++
tag = "R:one-idea-per-sentence"
title = "Give each sentence one idea, and each paragraph one point"
error_class = "Joining several ideas into one sentence with commas, dashes and which-clauses, so the reader must hold them all at once and drops one"
home = { kind = "domain", name = "prose" }
created = "2026-12-21"
origin = "codified"
source = "digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Write short sentences, and Paragraphs; Google developer documentation style guide, Lists -- read 2026-12-21"
status = { kind = "partial", by = "lint:vale:House.OneIdea", uncovered = "whether a sentence of 30 words or less joins several ideas", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the prose set, after measuring rules/ at commit 20920cc. The December sets (SQL, shell, JavaScript, Rattle) average 16 to 19 words a sentence, with 1 to 5 percent over 35 words. The global, low-latency and Java sets average 24 to 26 words, with 17 to 22 percent over 35."
+++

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
