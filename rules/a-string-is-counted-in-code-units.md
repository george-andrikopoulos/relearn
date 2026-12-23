+++
tag = "R:a-string-is-counted-in-code-units"
title = "length, slice and indexing count UTF-16 code units, not characters"
error_class = "Truncating, counting or comparing text with `length`, `slice` and `===` as if one unit were one character, so that an emoji is cut in half, a limit differs from what the user or the database counts, and two strings that look the same are unequal"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/text-limit + lint:relearn/text-cut + lint:relearn/chunk-decoded-alone", uncovered = "two spellings compared without normalize, and a limit or a cut written as a bare number", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, a family emoji had length 8, 5 code points and 1 segment, and the two spellings of an accented e were unequal."
+++

| Text | `length` | Code points, `[...s].length` | Seen by a person |
|---|---|---|---|
| `é` as one character | 1 | 1 | 1 |
| `é` as `e` and an accent | 2 | 2 | 1 |
| 😀 | 2 | 1 | 1 |
| 👨‍👩‍👧 | 8 | 5 | 1 |

* **Cut text between segments**, with `Intl.Segmenter`. `"😀".slice(0, 1)` is half a character, which
  becomes `�` when it is encoded.
* **Say what a limit counts.** A database column may count bytes or code points. Measure bytes with
  `new TextEncoder().encode(s).length`, and use the same unit on both sides.
* **Normalise before comparing or storing a key**: `s.normalize("NFC")`. The two spellings of `é` are
  otherwise two names.
* **Compare for people with `Intl.Collator`**, and not with `toLowerCase()`, which depends on the
  language for some letters (`[R:sort-takes-a-comparator]`).
* **Decode a stream with one decoder**: `TextDecoder` with `{ stream: true }`, or
  `setEncoding("utf8")` in Node. Decoding each chunk alone breaks a character that spans two.

Failure-mode check, for each `length` and `slice` on text: **what does it do to 👨‍👩‍👧, and who else
counts the same limit?**
