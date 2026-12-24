+++
tag = "R:a-dictionary-is-a-map"
title = "Keyed data whose keys come from outside is a Map, never a plain object"
error_class = "Using a plain object as a dictionary keyed by external input -- user names, tags, header names, JSON keys -- so a key such as `__proto__`, `constructor` or `toString` collides with inherited properties, `key in obj` is true for keys nobody stored, a recursive merge of attacker-controlled JSON pollutes Object.prototype for the whole process, and an index signature hides that a lookup can miss"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/dictionary-is-a-map + lint:no-prototype-builtins + compiler:TS2532", uncovered = "a read `o[key]` that finds `constructor`, and a merge done by a package", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. An object literal is the shortest way to write a dictionary in this language, and its key space is not empty: it already holds everything `Object.prototype` defines, including one key that rewrites the object's prototype when assigned, which is how a counting bug and a security vulnerability come from the same line."
+++

A plain object inherits from `Object.prototype`. Used as a dictionary, its key space already
holds `constructor`, `toString` and `hasOwnProperty`, and assigning to `obj["__proto__"]`
changes the object's prototype instead of storing a key.

```ts
const counts: Record<string, number> = {};
counts[word] = (counts[word] ?? 0) + 1;          // word "constructor": starts from a function

const counts = new Map<string, number>();
counts.set(word, (counts.get(word) ?? 0) + 1);   // any string is just a key
```

The serious form is **prototype pollution**: a deep merge or a path-setter given keys from
outside, such as `__proto__.isAdmin`, writes onto `Object.prototype`, and every object in the
process gains the property.

* **`Map` for keys you do not control**: every string is a key, iteration follows insertion
  order, `size` is exact, and `get` returns `T | undefined` honestly.
* **Where an object is required** — a JSON payload, say — create it with `Object.create(null)`,
  test membership with `Object.hasOwn`, and reject `__proto__`, `constructor` and `prototype` in
  any merge or path-set.
* **An index signature hides misses.** `Record<string, T>` claims every lookup returns `T`; with
  `noUncheckedIndexedAccess` it says `T | undefined`, which is the truth
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **A `Record` over a closed key union** — `Record<"read" | "write", Handler>` — is fine and
  checked: those keys are yours.

Failure-mode check, for every object indexed by a value from outside: **what happens when the
key is `__proto__`?**
