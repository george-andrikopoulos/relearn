---
name: project-stochos-lab
description: "Engineering discipline for the stochos-lab repository. Covers: no secrets in config repo; verify tracked after move"
---

# project: stochos-lab rules

## Keep secret-bearing, machine-local config out of a shared config repo [R:no-secrets-in-config-repo]

> Partly enforced by gate:listed-file-staged, and by pack-detector:gitleaks where the controls pack is installed; a secret inside a tracked, whitelisted file, a secret-bearing file not on the machine-local list, and a commit made with --no-verify is held by this instruction alone.

A repository of shared configuration sits beside files that look like configuration and must not be
shared.

* **Keep credentials, permission allowlists and per-machine settings out of the repository**, even
  (especially) when it is otherwise a config repository.
* **Version the shareable wiring in a file of its own**, separate from the secrets, so tracking the
  first never commits the second.
* **Rotate a secret that reached history.** Deleting it from the tree leaves it in every clone.

Failure-mode check: **could I publish this file as it stands, and would it be right on another
machine?**

## Verify a moved file is still tracked in a whitelist-gitignore repo [R:verify-tracked-after-move]

> Partly held by pack-test:moved-file-is-tracked where the controls pack is installed; whether a file that also changed its name or most of its content is still tracked is held by this instruction alone, and without the pack so is the whole rule.

A whitelist `.gitignore` ignores everything, then re-includes named paths. A file moved outside those
paths leaves version control with no error, and git reports only a deletion:

```bash
# .gitignore: /*  !/.gitignore  !/hooks/
mv hooks/run.sh bin/run.sh
git status --short                           #  D hooks/run.sh   (nothing about bin/)
git ls-files --error-unmatch bin/run.sh      # error: did not match any file(s); exit 1
git check-ignore -v bin/run.sh               # .gitignore:1:/*   bin/run.sh
```

* **After a move, ask git for the file at its new path**, with `git ls-files --error-unmatch`, before
  calling the change done.
* **Re-include the destination in `.gitignore` in the same change.**
* **Move with `git mv`.** It carries the index entry along, so the file stays tracked even at an
  ignored path. Re-include the path anyway: the next file added there is ignored.
* **Run the repository's tracking or deploy verification as the gate.** The failure is invisible
  precisely when you most assume the move was safe.

This is the class where a *correct* change has a silent side effect outside its own frame. On 2026-07-21
executables were moved out of an auto-writable directory for sound security reasons. The destination had
never been re-included, and the two scripts that made the rules monitor run at all existed on one disk
with no history for a day. `git status` showed two deletions, which read as intended.

Failure-mode check: **what did this correct change quietly stop tracking?**

(Clause recovered 2026-09-27. It survived only in the rules ledger's 2026-07-22 entry, in neither rule
home, until the 2026-08-16 audit found it and the port to this corpus did not carry it.)

<!-- relearn:generated v0.8.0 sha256=06149bdfd90622404c782896c8e613af9b0de3f631c296ab7d06935c6557f510 rules=R:no-secrets-in-config-repo,R:verify-tracked-after-move -- DO NOT EDIT; regenerate with `relearn build` -->
