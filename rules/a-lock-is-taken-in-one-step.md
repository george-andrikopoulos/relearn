+++
tag = "R:a-lock-is-taken-in-one-step"
title = "Runs of one script overlap: take the lock with a single command that fails for the later run"
error_class = "Testing for a lock file and then creating it, or sharing a fixed work file with no lock at all, so two runs started together both go on -- and leaving a lock behind that no later run may remove"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits bats-core e5b6e1b; nvm 67ac28d; pi-hole 165dde9c; dokku 9df45f6a6; pyenv cf6f3c32, for the stale lock -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:lock-tested-then-made + pack-test:test:ten-at-once.sh", uncovered = "a shared work file with no lock, and the stale lock that a crash leaves", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it, and a fifth had repaired the lock that outlives its owner. Reproduced on bash 5.2: of five runs that tested and then created the file, all five went on. With mkdir, one did."
+++

Cron starts a second run while the first is slow. Two terminals open together.

```bash
[ -e "$lock" ] || touch "$lock"          # five runs at once: five winners

exec 9>"$lock"                           # Linux: the kernel holds it
flock -n 9 || { echo "already running" >&2; exit 1; }

mkdir "$lock" 2>/dev/null || exit 1      # anywhere: made by exactly one
trap 'rmdir -- "$lock"' EXIT
```

* **Use `flock` where it exists.** The lock goes when the last holder of the descriptor ends, also after
  `kill -9`, so there is no old lock to judge.
* **Close it for what you leave running**: `daemon 9>&- &`. A background child inherits the descriptor and keeps
  the lock after the script is gone.
* **Never delete the file that `flock` locks.** The next run makes a new file with the same name, and both hold
  a lock (reproduced).
* **`mkdir`, or `set -o noclobber` with `>`, is one step.** A test followed by `touch` is two.
* **A lock made of a file outlives a crash.** Give it an age or an owner. To take over an old one, rename it
  first, since only one rename succeeds, and then look at its age again.
* **After waiting for a lock, look again at whether the work is still needed**
  (`[R:a-check-before-the-lock-is-made-again-inside]`).
* **Do not wait for ever**: `flock -w 60`.
* **Test it** by starting ten at once and counting the winners.

Failure-mode check: **if cron starts this twice in one second, what do the two runs share?**
