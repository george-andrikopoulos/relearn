+++
tag = "R:an-install-runs-other-peoples-code"
title = "An install runs other people's code, so install from the lockfile and choose which scripts may run"
error_class = "Running npm's `install` in CI instead of its `ci`, which may resolve versions nobody reviewed, letting every package in the tree run its own install script, or running `npx NAME` for a package that is not a dependency, so that a hijacked, misspelled or unrelated package executes with the developer's or the build's credentials"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-test:.npmrc + pack-detector:ci-install + pack-detector:npx-fetches", uncovered = "a package that acts when it is imported, and an install in a script that CI calls", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. With TypeScript not installed, `npx tsc` offered to fetch `tsc@2.0.4`, a package that is not the TypeScript compiler. npm 11.19 has `ignore-scripts` off by default."
+++

A dependency's install script runs as you, before you have used a line of it, and so does each of its
own dependencies.

* **CI and production run `npm ci`.** It installs exactly the lockfile and fails if `package.json`
  disagrees. Commit the lockfile, and read its diff: a one-line change can bring fifty packages.
* **Turn install scripts off** with `ignore-scripts=true` in the project's `.npmrc`, and rebuild by name
  the few that need theirs. It also stops your own `pre` and `post` scripts, so call those openly. npm 12
  blocks the scripts of dependencies by itself. npm 11 only warns, and with `strict-allow-scripts=true` it
  refuses. Both read the list `allowScripts` in `package.json`.
* **`npx NAME` fetches from the registry whatever has that name.** With TypeScript missing, `npx tsc`
  offers an old package called `tsc`, not the one you use. Install the tool as a dev dependency and use
  `npx --no-install`.
* **Check the name before adding it.** A package that an assistant suggests may not exist, or someone
  may have registered the name because assistants suggest it. Open its page and repository first.
* **Give the install step no secrets.** A publishing token or cloud key belongs only to the step that
  uses it (`[R:a-grant-is-derived-from-use]`).
* **Wait some days before taking a new release.** Most hijacked versions are found and removed quickly.
  `min-release-age=7` in `.npmrc` makes npm choose only versions that are at least seven days old.
* **Price it first** (`[R:price-every-dependency]`): the runtime already has `fetch`, `crypto.randomUUID`,
  `structuredClone`, a test runner and argument parsing.

Failure-mode check, for each line of the lockfile's diff: **who published this, and what did it run on
this machine?**
