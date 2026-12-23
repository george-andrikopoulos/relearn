+++
tag = "R:a-bundler-strips-types-it-never-checks"
title = "Types are checked by tsc in the gate, in strict mode; the bundler only strips them"
error_class = "Relying on the build to catch type errors when the build is esbuild, swc, Vite, Bun, tsx or Node's own type stripping, all of which erase types without checking them, or running the checker without `strict` -- so a type error ships, the editor's underline was the only check anyone ran, and the absence of `strict` lets `null`, implicit `any` and unchecked indexing through unnoticed"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "compiler:TS2322 + compiler:TS18047 + compiler:TS2532", uncovered = "whether the gate runs `tsc`, and a hand-written declaration file", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 when `domain-typescript` was created, the same day as the Python and PyO3 homes. The corpus carried disciplines for Rust, Java and Python and nothing for TypeScript, although `typescript` had been in `emit::domain_globs` from the start, so a home would have attached on reading any `.ts` or `.tsx` file. This rule leads because every other rule in the set assumes a checker runs, and in a modern TypeScript toolchain the default build does not run one: the fast tools are fast because they skip it."
+++

TypeScript's types exist only for the checker. The tools that turn `.ts` into running
JavaScript — esbuild, swc, Vite, Bun, `tsx`, Node's own type stripping — remove the
annotations and emit what is left. They do not check. A program full of type errors builds,
bundles and runs.

* **`tsc --noEmit` runs in the gate**, over the whole project, and fails the build —
  alongside the bundler, not instead of it. An editor's diagnostics are advice to whoever has
  the file open.
* **`"strict": true`, plus two flags that it does not include**: `noUncheckedIndexedAccess`
  (an array element or record lookup is `T | undefined`, which is what it is at runtime) and
  `exactOptionalPropertyTypes` (an optional property may be absent, not set to `undefined`:
  `[R:an-optional-property-says-if-undefined-fits]`).
  Without `strictNullChecks` every type silently includes `null` and `undefined`, and most of
  the other rules in this set hold nothing.
* **Write `strict` down.** It is on by default since TypeScript 6 and was off in 5, so without it the same
  file is checked in one place and not in the other.
* **Keep TypeScript 6 beside 7 for the type-aware lints.** typescript-eslint 8.76 and 8.77 stop with an
  error on TypeScript 7. Oxlint with `--type-aware` runs without it.
* **Suppressions are counted.** `// @ts-ignore` silences whatever error is on the next line,
  including one introduced later; `// @ts-expect-error` fails once the error it expects is
  gone, so it cannot outlive its reason. Use the second, with the reason beside it, and lint
  the first away (`@typescript-eslint/ban-ts-comment`).
* **`skipLibCheck` skips every declaration file**, your own included. Keep hand-written
  types in `.ts` source, where they are checked.

This is `[R:guarantee-needs-a-reader]` for a language whose reader is optional by design;
`[R:a-type-hint-is-checked-or-it-is-a-comment]` is the same rule in Python.

Failure-mode check: **if I introduce a type error now, which command in the gate fails?**
