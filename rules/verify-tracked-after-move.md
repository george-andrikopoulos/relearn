+++
tag = "R:verify-tracked-after-move"
title = "Verify a moved file is still tracked in a whitelist-gitignore repo"
error_class = "Moving a file in a repository whose .gitignore is a whitelist, so it falls outside the re-included paths and leaves version control unnoticed"
home = { kind = "project", path = "stochos-lab" }
created = "2026-08-13"
origin = "mined"
status = { kind = "partial", by = "pack-test:moved-file-is-tracked", uncovered = "whether a file that also changed its name or most of its content is still tracked", date = "2026-12-23" }
incident = "stochos-lab operating model, tagged [R:verify-tracked-after-move] there. The repo IS the live ~/.claude tree, guarded by a whitelist .gitignore, so a file moved out of a re-included path silently leaves version control -- the loss is invisible until something that depended on it is missing. The standing mitigation is to run the deploy/track verification (`verify-deploy`) after any relocation, which catches an artifact that dropped out of tracking."
+++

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
