+++
tag = "R:a-regex-can-take-exponential-time"
title = "A regular expression applied to outside input can take exponential time, so bound the input and keep the pattern simple"
error_class = "Matching text from outside against a pattern with nested or overlapping repetition, such as `^(a+)+$` or `(\\w+\\s?)*$`, so that a short string that almost matches takes seconds or years and stops the whole process, or building a pattern from user text without escaping it"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:redos/no-vulnerable + lint:relearn/pattern-from-text", uncovered = "the length limit on outside text, and a pattern inside a package", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `/^(a+)+$/` against 28 letters `a` and one `!` took 1.4 seconds."
+++

The engine backtracks: when a match fails, it tries every other way to divide the text. Where one
repetition sits inside another over the same characters, the number of ways doubles with each
character.

```js
/^(a+)+$/.test("a".repeat(28) + "!")   // 1.4 s on one machine, and each further "a" about doubles it
```

Nothing can interrupt it, and it holds the only thread (`[R:a-long-task-blocks-every-other]`), so one
request stops the server.

* **Limit the length first**, before the pattern runs, to what the field can really hold.
* **Avoid a repetition inside a repetition**, and neighbours that match the same characters:
  `(\w+\s?)*`, `(a|a)*`, `.*.*`. Write the pattern so that each character can be consumed in only one
  way.
* **Anchor it** with `^` and `$`. An unanchored pattern is tried again from every position.
* **Prefer a parser or plain string methods** for structured text: `new URL(s)`, `split`,
  `startsWith`. An address is checked by sending mail to it, not by a page of pattern.
* **Escape text that becomes part of a pattern** with `RegExp.escape(s)` where the runtime has it, as
  Node 24 does. Never accept a whole pattern from a user, unless a linear-time engine such as RE2
  runs it.
* **Lint the patterns, and let a check that gives up fail.** `redos/no-vulnerable` in ESLint passes a
  pattern when its own check fails or times out, unless `ignoreErrors` is `false`.
* **Test the near miss.** A pattern is fast on what it accepts. The slow case is a long input that
  fails at its last character.

Failure-mode check, for each pattern that meets outside text: **how long does it take on the longest
input allowed, when the last character is wrong?**
