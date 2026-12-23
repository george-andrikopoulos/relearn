+++
tag = "R:an-array-is-walked-with-for-of"
title = "Walk an array with for...of, never for...in, and never leave holes in one"
error_class = "Using `for...in` on an array, which gives string keys and includes anything added to a prototype, or making holes with `delete` or `new Array(n)`, which `map` and `forEach` skip without a word"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:no-restricted-syntax + lint:@typescript-eslint/no-array-delete + lint:unicorn/no-new-array", uncovered = "adding or removing while walking, and a hole made by writing past the end", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `for...in` over a two-element array gave the strings \"0\" and \"1\" and a property added to the prototype, and `new Array(3).map(() => 1)` filled nothing."
+++

```js
for (const i in [7, 8]) i + 1;             // "01", "11": the keys are strings
new Array(3).map(() => 1);                 // three holes: the callback never ran
Array.from({ length: 3 }, () => 1);        // [1, 1, 1]
delete xs[1];                              // leaves a hole; the length is unchanged
```

* **`for (const x of xs)`** for the values, and `xs.entries()` where the index is needed too. It also
  works on a `Map`, a `Set`, a string and a generator, and it allows `await`, `break` and `return`.
* **`Object.entries(o)` for an object's own keys.** `for...in` also walks what it inherits.
* **Remove with `filter` or `toSpliced`**, and not with `delete`.
* **`new Array(n).fill([])` puts one array in every slot.** Use `Array.from` with a function when each
  needs its own.
* **Do not add or remove while walking.** `splice` inside the loop skips the next element. Build a new
  array instead.
* **An index out of range is not an error**: `xs[xs.length]` is `undefined`, and the fault shows up
  somewhere else. Use `xs.at(-1)` for the last one, and check for an empty array.

ESLint's `no-restricted-syntax` can refuse `ForInStatement`, and `no-sparse-arrays` refuses a hole in a
literal.

Failure-mode check, for each loop: **are these keys or values, and what happens with an empty array?**
