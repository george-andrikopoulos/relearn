+++
tag = "R:a-declaration-depends-on-what-it-names"
title = "Ship every type that your declaration files name"
error_class = "Publishing `.d.ts` files that import from a package listed only in `devDependencies`, or that use Node or DOM types without saying so, so that a user's build fails inside `node_modules`, or with `skipLibCheck` the types silently become `any`"
home = { kind = "domain", name = "typescript" }
created = "2026-12-23"
origin = "codified"
source = "Commits socket.io 07cbe151; vite 57916a476; material-ui 135d00a409; polaris ef4d6da91; vue core 11c2ad4a; hono eb9c1126; nest 40adeb15f; solid fb4e637a; TanStack query be3746f06 -- read 2026-12-23"
status = { kind = "partial", by = "pack-detector:type-not-installed + pack-detector:user-build:TS2307 + pack-detector:user-build:TS2591", uncovered = "a declared version range that allows a version with other types", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Nine projects had fixed it. The commits of material-ui and vue say that the entry moves back into dependencies: it had been right once."
+++

A declaration file is code for the user's compiler. What it imports must be installed on the user's machine.

```ts
// node_modules/lib-dep/dist/index.d.ts, where nothing installs the types of "ws"
import type { Socket } from "ws";
export declare function connect(): Socket;

connect().anything.at.all;      // in the user's code
```

With `skipLibCheck: false` this gave `TS2307: Cannot find module 'ws'`. With `skipLibCheck: true` it
compiled without a word, because `Socket` had become `any`. This ran with TypeScript 7.1.2.

* **Put `@types/x` in `dependencies`** when a declaration names a type of `x`. It is not a development tool.
* **Make it an optional peer dependency** when the user should choose the version, as vite does for
  `@types/node`.
* **Or do not name it.** hono wrote the few members out, so that its types need no DOM library.
* **Look for what you did not write**: a `/// <reference types>` that the compiler added, and re-exports of a
  file that `stripInternal` emptied.
* **Test the package from outside.** Run `npm pack`, install the file in an empty project, and run `tsc` with
  `skipLibCheck: false`. Inside your own repository every development package is there.

Failure-mode check: **for each import in the published `.d.ts` files, which entry of `package.json` installs
it for the user?**

The same test for the code is `[R:test-the-javascript-you-ship]`.
