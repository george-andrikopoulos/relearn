+++
tag = "R:each-export-names-its-types"
title = "Name the types in every entry of `exports`"
error_class = "Adding an `exports` map to `package.json` without a `types` condition in each entry, or with declaration files whose relative imports have no extension, so that the package has types in an old resolver and none under `nodenext` or `bundler`"
home = { kind = "domain", name = "typescript" }
created = "2026-12-23"
origin = "codified"
source = "Commits jose 5a6d8f0; effect 713e29a37; hono 26084dbd; svelte eaa9ffa33; angular da056a1fe2; sequelize 23a0cb45; socket.io 605de78d; deno d1cdf65b1, a way round for such packages -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:attw:UntypedResolution + pack-detector:attw:InternalResolutionError + pack-detector:publint:EXPORTS_TYPES_SHOULD_BE_FIRST", uncovered = "an entry whose types are found and describe something else", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven packages had fixed it. In angular one sub-path had been forgotten."
+++

Once `package.json` has `exports`, a modern resolver no longer reads the `types` field at the top.

```json
{ "types": "./dist/index.d.ts",
  "exports": { ".": { "import": "./dist/esm.js" } } }
```

Under `nodenext` the import gave `TS7016: Could not find a declaration file`, and the compiler added that
there are types which it could not reach through `exports`. The old resolver found them.

* **Put `types` into each entry, and put it first.** Conditions are tried in order. TypeScript 5.9 and 7.1
  still found it when it stood last in my test, but Deno needed a special case for such packages.
* **Do it for every sub-path**, patterns such as `"./locales/*"` too.
* **Write the extension inside declaration files.** With `export * from "./thing"` in the `.d.ts` the name was
  missing under `nodenext` (`TS2305`), and `skipLibCheck` hid the reason. Under `bundler` it worked.
* **Give each format its own declarations** when you ship both: `import` with `.d.mts`, `require` with
  `.d.cts`. One ES module declaration for both gave `TS1471` on `require` under `node16`.
* **Check the packed file**: `npx @arethetypeswrong/cli --pack .` reported this package as "No types" for
  `node16` and `bundler`, and as fine for `node10`.

Failure-mode check: **does each entry of `exports` resolve to types under `nodenext` and under `bundler`?**

What Node itself loads is `[R:test-the-javascript-you-ship]`.
