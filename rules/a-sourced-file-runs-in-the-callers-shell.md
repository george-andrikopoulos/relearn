+++
tag = "R:a-sourced-file-runs-in-the-callers-shell"
title = "A file that others `source` runs under their options, aliases and `IFS`, and must leave them as it found them"
error_class = "Writing a file that is loaded with `source` as if it were a program of its own, so it breaks under the user's `set -u`, `noclobber`, `IFS` or `alias grep`, or leaves its own `set -e`, `IFS` or folder behind in the user's shell"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits rbenv a5a1c4d; asdf b7dd291; fzf 4603d54, 1ecfa38, 56100f0; bash-it a336f99; oh-my-bash 098e3ff; nvm b1b3a00, c5ed25a; ohmyzsh 9a67e3b3, 303ae797; direnv fc7d7d1 -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:sourced-file-changes-the-caller + pack-test:test:sourced-leaves-no-trace.sh", uncovered = "functions that the test does not call, and zsh", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it, several of them more than once. Reproduced on bash 5.2: a library line `set -e` ended the shell that had sourced it at its next failing command."
+++

A prompt, a completion, a version manager and a `lib.sh` are not programs. They are lines typed into somebody
else's shell.

```bash
[ -n "$NVM_DIR" ]            # under the caller's set -u: unbound variable
ls | grep -c x               # their alias or function called grep, not the program
echo "$v" > "$tmp"           # refused under their noclobber, when mktemp has made the file

[ -n "${NVM_DIR-}" ]
command ls | command grep -c x
printf '%s\n' "$v" >| "$tmp"
```

* **Give every variable you do not own a default**: `${NAME-}`.
* **Call programs through `command`.** `\grep` steps past an alias and still runs a function of that name. In
  zsh, use `builtin cd`: there `command cd` looks for a program.
* **Never write `set -e`, `IFS=`, `shopt` or `cd` at the top level** of such a file. The caller keeps them, and
  their shell closes at the next command that fails.
* **Declare `local` for every name in a function**, `IFS` too: `local IFS=:`.
* **Where you need your own options, give the function a subshell for a body**: `f() ( set +eu; IFS=; ... )`.
  Nothing it sets comes back, so print the result.
* **Better: keep the sourced part to the few lines that must change the shell**, and put the rest in a script
  that it runs.
* **Test it loaded into a hostile shell**: `set -euf -o noclobber; IFS=:; alias grep='grep --color=always'`.

Failure-mode check: **what does this line do under `set -u`, and what is different in the caller afterwards?**

An `EXIT` trap that a function sets is the caller's as well: `[R:cleanup-lives-in-an-exit-trap]`.
