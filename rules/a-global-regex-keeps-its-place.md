+++
tag = "R:a-global-regex-keeps-its-place"
title = "A regular expression with the g or y flag remembers where it stopped, so never share one between calls to test or exec"
error_class = "Keeping a `/.../g` or `/.../y` pattern in a constant and calling `test` or `exec` on it for unrelated strings, so that each call starts where the last one stopped and the same input is accepted, then refused, then accepted"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/stateful-regex + lint:relearn/given-regex + lint:unicorn/no-unsafe-string-replacement", uncovered = "a kept pattern that a package exports, and a replacement held in an object that another function applies", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, three calls of `/a/g.test(\"a\")` on one pattern gave true, false, true."
+++

A pattern with `g` or `y` is an object with state. `test` and `exec` start at its `lastIndex` and
move it after a match.

```js
const HAS_A = /a/g;
HAS_A.test("a");   // true
HAS_A.test("a");   // false: it started at index 1
HAS_A.test("a");   // true again
```

As a validator, it refuses every second valid input. A test that calls it once passes.

* **To ask whether a string matches, leave `g` off.** It has no use there.
* **To find every match, use `s.matchAll(re)`** or `s.replaceAll`. Both need the `g`, and neither leaves
  state behind. `matchAll` copies the pattern *with* its `lastIndex`, so it misses matches if a `test`
  had moved it. Give it a pattern of its own.
* **A loop over `exec` creates its pattern inside the function** that loops, and never leaves the
  loop early with a shared one.
* **In a replacement string, `$` is special**: `$&` is the match and `$1` a group. Where the
  replacement is data, pass a function: `s.replace(re, () => value)`.

Failure-mode check, for each pattern in a constant: **does it have `g` or `y`, and does any caller
use `test` or `exec`?**
