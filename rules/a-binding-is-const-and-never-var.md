+++
tag = "R:a-binding-is-const-and-never-var"
title = "Declare with const, use let to reassign, never var, and run everything in strict mode"
error_class = "Declaring with `var`, which belongs to the whole function, so that closures made in a loop all see its last value -- or, in a script that is not strict, assigning to a misspelled name and silently creating a global"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:no-var + lint:prefer-const + lint:no-undef", uncovered = "whether a script inside an HTML file is checked", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, three closures over a `var` loop gave 3, 3, 3 where `let` gave 0, 1, 2, and a misspelled assignment made a global in a sloppy script and threw a ReferenceError in a strict one."
+++

```js
for (var i = 0; i < 3; i++) later.push(() => i);   // 3, 3, 3: one variable
for (let i = 0; i < 3; i++) later.push(() => i);   // 0, 1, 2: a new one each time

function f() { totl = 5; }    // not strict: creates a global; strict: ReferenceError
```

* **`const` by default.** A reader then knows that the name never changes. It says nothing about the
  object behind it (`[R:readonly-is-a-compile-time-promise]`).
* **`let` where the name is really reassigned**, declared where it is first needed. Reading it before
  that line throws, where a `var` would give `undefined`.
* **Write modules.** An ES module and a class body are always strict. An old script or a CommonJS file
  is not, until `"use strict"` is its first statement. Set `"type": "module"` in `package.json`.
* **Do not start a value on the line after `return`.** The newline ends the statement, so
  `return` followed by an object on the next line returns `undefined`.
* **Let the linter hold it**: ESLint's `no-var`, `prefer-const`, `no-undef` and `no-unreachable`.

Failure-mode check, for a function made in a loop: **which variable does it see when it runs, and is
there one for each turn?**
