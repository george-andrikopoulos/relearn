+++
tag = "R:test-the-javascript-you-ship"
title = "Tests and type checks run against the module resolution and the output that production runs"
error_class = "Running tests through a transform -- vitest, jest with a TypeScript transformer, tsx -- that resolves path aliases, mixes ESM and CommonJS and ignores type errors differently from the compiled output production runs, so a `@/lib` alias, a missing `.js` extension in an ESM import, a default-import interop or a file left out of the build works in every test and fails at startup in production"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "compiler:TS2307 + pack-detector:import-not-found + pack-detector:does-not-load", uncovered = "a path that only runs after start-up, and an entry that is not the main one", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The global rule on verifying through the production path names a stand-in channel; in a TypeScript project the stand-in is the test runner's own transform and resolver, and the breaks it lets through are all configuration, which is exactly what a unit test cannot see."
+++

`[R:verify-through-production-path]`: in a TypeScript project the production path is the
emitted JavaScript, loaded by the runtime's module resolver, with dependencies installed from
the lockfile. The test runner usually runs none of that: it transforms each file on the fly,
resolves imports with its own resolver and configuration, and — like every transformer — does
not type-check (`[R:a-bundler-strips-types-it-never-checks]`).

The breaks this lets through are configuration:

* **Path aliases** (`"paths"` in `tsconfig.json`) are a checker feature. `tsc` does not rewrite
  them in its output and Node does not read `tsconfig.json`, so `import "@/db"` works in the
  editor and in tests and fails under `node dist/main.js` unless the build or the
  `package.json` `imports` field provides it.
* **ESM resolution needs the extension.** Under `"module": "nodenext"` a relative import is
  written with `.js`, even in a `.ts` file; leaving it off type-checks under a looser
  `moduleResolution` and fails at runtime.
* **ESM and CommonJS interop** — a default import of a CommonJS package, `require` of an
  ESM-only one — behaves differently under a transformer's helpers and under Node.

So:

* **One `moduleResolution` for every tool**: `nodenext` for code Node runs, `bundler` only when a
  bundler produces what ships, and the test runner reads the same configuration.
* **A smoke test runs the built artefact.** Build exactly as the release does, start it, and
  exercise one real path. A library is packed (`npm pack`) and imported from a scratch project,
  which is how its users will meet it.
* **`tsc --noEmit` is its own stage**, because the test run proves nothing about types.

Failure-mode check: **which file and which resolver does production load — and did any test go
through them?**
