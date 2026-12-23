+++
tag = "R:an-import-cycle-reads-a-name-too-early"
title = "Modules that import each other see unfinished exports, so break the cycle"
error_class = "Letting two modules import each other, directly or through an index file, so that whichever loads first reads the other's constant or class before it exists -- a ReferenceError in ES modules, a silent `undefined` in CommonJS -- depending on which file the program or test happened to load first"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:import-x/no-cycle + lint:@typescript-eslint/no-require-imports", uncovered = "work done when a module loads, and every cycle in a CommonJS project", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, the ES module pair threw `Cannot access 'LIMIT' before initialization`, and the CommonJS pair computed NaN and went on with a warning."
+++

Modules run in order, once each. In a cycle, one of them must run before what it imports is ready.

| | A constant or class used at load time | A function declaration |
|---|---|---|
| ES modules | throws a `ReferenceError` | works, because it is hoisted |
| CommonJS | `undefined`, so `LIMIT + 1` is `NaN` | `undefined`, if not yet exported |

It works from one entry point and fails from another, so a passing test proves only its own order.

* **Move what both need into a third module** that imports neither. A cycle nearly always means that
  one file holds two things.
* **Import from the file that defines a name**, not from its own folder's `index.js`. Those index files
  are the usual source of cycles that nobody wrote.
* **Do nothing at load time but define.** Reading configuration, opening a connection or registering a
  handler goes into a function that `main` calls, and the order is then written down.
* **Check for cycles in the gate**: `import-x/no-cycle` in ESLint, or `madge --circular`. For `.ts` files
  the lint reports nothing until `import-x/extensions` lists `.ts`, and an import written as `./b` or
  `./b.js` needs a resolver too. Make a cycle on purpose and see it reported.
* **Read Node's warning** about a "non-existent property … inside circular dependency" as an error.

Failure-mode check, for each import: **does anything this file loads import this file again, and do I
use the name before both have finished?**
