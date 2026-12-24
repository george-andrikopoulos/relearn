---
name: domain-shell
description: "Engineering discipline for working in shell. Covers: a command in a loop eats its input; a declaration hides its commands exit; a destructive path is proved non empty; a failed cd stops the script; a filename can be anything; a function returns its last commands status; a lock is taken in one step; a loop over nothing is not a pass; a piped loop runs in a subshell; a pipeline reports its last command; a process substitution loses its exit; a redirect empties its target first; a sourced file runs in the callers shell; a temporary path is private; a test operator is not arithmetic; a tool has many authors; a tools output depends on the locale; a value in a pattern is a pattern; a value is printed with printf; an unmatched glob is its own text; cleanup lives in an exit trap; curl calls an error page a success; errexit is off inside a condition; never build a command from text; quote every expansion; shell stays small and checked; the shebang names the shell it needs; uname names the kernel"
---

# domain: shell rules

## A command inside `while read` shares its standard input and can swallow the rest of the list [R:a-command-in-a-loop-eats-its-input]

> Partly held by lint:SC2095 + lint:sg:loop-body-reads-stdin where the controls pack is installed; whether a program of your own inside the loop reads its standard input is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC2095; bash(1) 5.2, REDIRECTION -- read, and the examples run on bash 5.2.21, 2026-12-21.

The loop and every command in its body read the same descriptor. The first one that reads it wins.

* **Close it for the command**: `ssh -n host cmd`, `ffmpeg -nostdin`, or `cmd </dev/null` for
  anything else.
* **Or give the list a descriptor of its own**, which protects against every command in the body,
  including the one added next year:

```bash
while read -r -u 3 host; do
    ssh "$host" uptime
done 3< hosts.txt
```

* **Count.** Print how many items were processed and compare with how many there were. The symptom is
  "only the first host was updated", and the exit status is 0.
* **ShellCheck knows only a few commands by name.** A function or a script of yours that calls `ssh`
  is not flagged.
* **`read` needs `-r`**, or it eats backslashes, and `IFS=` in front when leading spaces matter. A last
  line with no newline is skipped unless the loop is `while read -r x || [ -n "$x" ]`.

Failure-mode check: **does anything in this body, or anything it calls, read standard input?**

## `local x=$(cmd)` succeeds whatever `cmd` did: declare first, then assign [R:a-declaration-hides-its-commands-exit]

> Held by lint:sg:declared-with-its-command where the controls pack is installed; elsewhere by this instruction alone.

> Written down from ShellCheck SC2155 and SC2312 (optional check); bash(1) 5.2, SIMPLE COMMAND EXPANSION -- read, and the examples run on bash 5.2.21, 2026-12-21.

A plain assignment carries the status of its command substitution. Add `local` in front and the
status is that of `local`.

```bash
local dir=$(mktemp -d)       # mktemp fails, dir is empty, the script goes on
rm -rf "$dir/"*              # and this is now the root directory

local dir
dir=$(mktemp -d) || return   # the failure is seen
```

* **Two statements, always**, for `local`, `export`, `readonly`, `declare` and `typeset`. A constant
  (`local n=0`) is fine on one line.
* **Never put a command that can fail inside another command's arguments.** `echo "at $(git rev-parse
  HEAD)"` prints an empty string and exits 0. Assign it, check it, then print it.
* **An empty result is not an error either.** If the value must exist, say so on use with
  `"${dir:?}"` (`[R:a-destructive-path-is-proved-non-empty]`).

ShellCheck reports the first by default, but not for `declare -r x=$(cmd)` or `local -a x=($(cmd))`. The
second needs `enable=check-extra-masked-returns`.

Failure-mode check: **if this command printed nothing and failed, what would the variable hold?**

## Before `rm -rf` under a variable, prove the variable is not empty [R:a-destructive-path-is-proved-non-empty]

> Partly held by lint:SC2115 + lint:sg:destructive-path-unproved where the controls pack is installed; a path put together earlier in a variable, and `git clean`, `mv` or `rsync --delete` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC2115; bash(1) 5.2, Parameter Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`"${dir:?}"` on the line that deletes.** It stops the script when the variable is unset **or**
  empty. `set -u` only sees unset, and a failed `$(...)` gives you empty
  (`[R:a-declaration-hides-its-commands-exit]`).

```bash
rm -rf "$dir/"*              # empty dir: everything under /
rm -rf -- "${dir:?}/"*       # empty dir: the script stops
```

* **Delete only what you made.** Create it with `mktemp -d`, keep that one variable, and remove it in
  the exit trap (`[R:cleanup-lives-in-an-exit-trap]`). Do not rebuild the path from its parts.
* **For a path that came from outside**, check that it is where you expect: resolve it with
  `realpath` and compare the prefix, slash included, before touching it.
* **Print the target first** when a person is running it, and offer a dry run.

Failure-mode check: **what is the largest thing this line deletes if one variable is empty?**

## A `cd` that fails leaves the script in the old folder: check it on the same line [R:a-failed-cd-stops-the-script]

> Partly held by lint:SC2164 + lint:sg:cd-unchecked where the controls pack is installed; a `cd` in a sourced file, and a `CDPATH` that leads elsewhere is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC2164 -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`cd "$dir" || exit`** in a script, `|| return` in a function. Do it under `set -e` too: a caller
  can have switched that off (`[R:errexit-is-off-inside-a-condition]`), and ShellCheck stops reporting
  an unchecked `cd` as soon as the file says `set -e`.
* **Do it in a subshell when the change is temporary**, so there is no way back to get wrong:

```bash
( cd "$dir" && make )       # the script itself never moved
```

* **Prefer not to move at all.** `git -C "$dir"`, `make -C`, `tar -C` and a full path say on the line
  itself where the work happens.
* **A script that reads its own neighbours starts from its own folder**, not from wherever it was
  called: `cd "$(dirname "$0")/.." || exit 2`.
* **Unset `CDPATH`, or write `cd ./name`,** in a script that others run: with it set, `cd name` can go
  to another tree and print the path into a `$(...)`.

Failure-mode check: **if this folder did not exist, what would the next line touch?**

## A file name can hold spaces, newlines and a leading dash: never parse `ls`, and end the options [R:a-filename-can-be-anything]

> Partly held by lint:SC2045 + lint:SC2044 + lint:sg:names-by-the-line where the controls pack is installed; a missing `--` before a name that begins with `-` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC2045 and SC2035; bash(1) 5.2, Pathname Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21.

Only `/` and the NUL byte are ruled out in a name. Every text list of names is ambiguous.

* **Use a glob, not `ls`**: `for f in ./*`. The `./` also means that no name can start with a dash.
* **For a tree, use NUL-ended names from end to end:**

```bash
find . -name '*.log' -print0 | xargs -0 rm --
find . -name '*.log' -exec rm -- {} +        # or without the pipe
while IFS= read -r -d '' f; do ...; done < <(find . -print0)
```

* **`--` before any name that came from outside**: `rm -- "$f"`, `grep -e "$pat" -- "$f"`,
  `git checkout -- "$f"`.
* **`git` and others quote unusual names in their output.** Use the `-z` form: `git ls-files -z`.
* **Someone else may choose the name**: an upload, an archive, a branch. Treat it as input, and never
  put it in a string that is run (`[R:never-build-a-command-from-text]`).

Failure-mode check: **what happens here to a file named `-rf`, and to one named `a b`?**

## A function's status is that of its last command: return the failure where it happens [R:a-function-returns-its-last-commands-status]

> Partly held by lint:sg:function-ends-in-test-and + pack-test:test:fails-with-its-tool.sh where the controls pack is installed; a function whose last line is an `if`, a cleanup or a message, on paths that the test does not run is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits acme.sh 787b05ed, f5f2242d; nvm 0bcbb6f, a549731; pi-hole 1d61ab09, 2aa38f4f; bats-core 87380dc -- read 2026-12-23.

| The function ends with | Status | What it hides |
|---|---|---|
| `export_key; if [ -n "$v" ]; then echo ok; fi` | 0 | the export failed |
| `export_key; echo done` | 0 | the export failed |
| `export_key; [ -n "$v" ] && echo ok` | 1 | nothing: the export **worked** |

```bash
export_key() {
    openssl pkcs12 -export ... || return
    if [ -n "$verbose" ]; then echo "exported"; fi
}
```

* **Write `|| return` on the command that matters.** With no number it passes on the status it got.
* **Do not end a function with `[ ... ] && cmd`.** A false test becomes the function's status, and under
  `set -e` it stops the caller. Use `if`, which gives 0 when there was nothing to do.
* **Before a cleanup line, keep the status**: `cmd; rc=$?; rm -f "$tmp"; return "$rc"`.
* **Join steps with `&&`, not `;`**, also in a command sent through `ssh`. With `;` only the last step
  counts, and the later ones run on what the failed one left.
* **Print "done" only after the check.** acme.sh printed Success for an export that had failed.
* **Put single quotes round a trap that reads `$?`.** In double quotes it is read when the trap is set.
* **Test each function with its main command replaced by `false`.**

Failure-mode check: **if the important command here fails, which line turns that into the function's
status?**

`[R:a-declaration-hides-its-commands-exit]` and `[R:a-pipeline-reports-its-last-command]` lose the status on
one line. This loses it across lines.

## Runs of one script overlap: take the lock with a single command that fails for the later run [R:a-lock-is-taken-in-one-step]

> Partly held by lint:sg:lock-tested-then-made + pack-test:test:ten-at-once.sh where the controls pack is installed; a shared work file with no lock, and the stale lock that a crash leaves is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits bats-core e5b6e1b; nvm 67ac28d; pi-hole 165dde9c; dokku 9df45f6a6; pyenv cf6f3c32, for the stale lock -- read 2026-12-23.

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

## A script that checks things fails when it found nothing to check, or a tool it needs is missing [R:a-loop-over-nothing-is-not-a-pass]

> Partly held by pack-test:test:empty-folder.sh where the controls pack is installed; a script that nobody runs in an empty folder, and a tool that is missing is held by this instruction alone, and without the pack so is the whole rule.

> Written down from relearn scripts/check.sh, which exits 2 for a missing jq; bash(1) 5.2, Shell Function Definitions and exit -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **Count, print the count, and refuse zero:**

```bash
checked=0; failed=0
for f in ./tests/*.sh; do
    [ -e "$f" ] || continue
    bash "$f" || failed=$((failed+1))
    checked=$((checked+1))
done
echo "checked $checked, failed $failed"
[ "$checked" -gt 0 ] || { echo "nothing was checked" >&2; exit 2; }
[ "$failed" -eq 0 ]
```

* **Check for the tools at the top**: `command -v jq >/dev/null || { echo "jq is missing" >&2; exit 2; }`.
  Status 127 in the middle of a pipeline is easy to lose.
* **Keep "could not check" apart from "failed".** One status for each, both non-zero.
* **Return the count of failures as 0 or 1, never as the status.** A status is one byte, so 256 failures
  exit 0.
* **Prove it can fail** by feeding it one known-bad input, once, on every run or in its own test
  (`[R:evidence-must-discriminate]`).

Failure-mode check: **if every path in this script were wrong, what would it exit with?**

## A loop at the end of a pipe runs in a subshell: its variables and its `exit` stay there [R:a-piped-loop-runs-in-a-subshell]

> Partly held by lint:SC2030 + lint:SC2031 + lint:sg:exit-in-piped-loop where the controls pack is installed; a value that another function or file reads after the loop is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, Pipelines and shopt lastpipe; ShellCheck SC2030 and SC2031; Google Shell Style Guide, Pipes to While -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23.

In bash, dash and busybox each command in a pipeline runs in its own subshell. Nothing it sets comes back.
zsh runs the last one in the script itself, so there the variable survives and `exit` ends the script.

```bash
failed=0
list | while read -r f; do check "$f" || failed=1; done
exit "$failed"                                   # always 0

while read -r f; do check "$f" || failed=1; done < <(list)
exit "$failed"                                   # right, but list's own status is lost
```

* **Feed the loop by redirection**: from a file, `<<<"$out"`, or `< <(cmd)`. Capturing first keeps the
  producer's status too: `out=$(list) || exit`.
* **An empty here-string is still one line.** `<<<""` runs the loop once with an empty value, so skip
  it: `[ -n "$f" ] || continue`.
* **`exit` inside a piped loop ends the loop**, not the script. So does `return`.
* **A flag that guards a verdict is the dangerous case**: it fails towards green.

Failure-mode check: **is anything set inside this loop read after `done`?**

## A pipeline's status is its last command's, and `pipefail` has a trap of its own [R:a-pipeline-reports-its-last-command]

> Partly held by lint:SC2312 + lint:sg:early-reader-under-pipefail where the controls pack is installed; a pipeline under `pipefail` whose status nobody reads is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, Pipelines and SIGPIPE; ShellCheck SC2312 -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on zsh 5.9.3, 2026-12-23.

`a | b` exits with the status of `b`. The global rule about checks is
`[R:verdict-survives-the-channel]`; this is how to write the pipeline.

* **Put `set -o pipefail` at the top of a bash script.** The status becomes that of the rightmost
  command that failed. It is off by default, and older `sh` implementations refuse it
  (`[R:the-shebang-names-the-shell-it-needs]`).
* **With `pipefail`, never end a pipeline in a command that stops reading early.** `grep -q`,
  `head` and `sed q` exit at their answer, the producer is killed by SIGPIPE, and the pipeline
  reports 141. It depends on how much was still to be written, so it passes on a small input.

```bash
if producer | grep -q x; then ...          # a match can take the else branch
out=$(producer) || exit                    # the producer's own status
if grep -q x <<<"$out"; then ...           # and then the question
```

* **When each stage matters, read `PIPESTATUS`** on the very next line, copied whole:
  `st=("${PIPESTATUS[@]}")`. Any command in between replaces it. In zsh
  that name is empty: the array is `pipestatus`.
* **Do not answer 141 with `|| true`.** That hides the producer's real failures as well.

Failure-mode check: **if the first command of this pipeline failed, which line would notice?**

## The command inside `<(...)` can fail and nothing sees it: capture it, or `wait` for it [R:a-process-substitution-loses-its-exit]

> Held by lint:sg:process-substitution-unread where the controls pack is installed; elsewhere by this instruction alone.

> Written down from bash(1) 5.2, Process Substitution; ShellCheck SC2312 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57, zsh 5.9.3 and ShellCheck 0.11.0, 2026-12-23.

This is the other side of `[R:a-piped-loop-runs-in-a-subshell]`: the usual fix for the lost variable
loses the status.

* **If the output fits in memory, capture it first:**

```bash
out=$(find_targets) || exit
while read -r t; do ...; done <<<"$out"
```

* **If it does not, collect the status after the loop** (bash 4.4 and later):

```bash
while read -r t; do ...; done < <(find_targets)
wait $! || exit                  # find_targets' own status
```

  Before 4.4, and in zsh, that `wait` gives 127 even when all went well. ShellCheck reports the line with
  SC2312 all the same, so disable it there with the reason. It says nothing when `||` follows, as in
  `cat <(cmd) || true`.
  It must be the next command, since `$!` is only the most recent one. With two substitutions on a line,
  as in `diff <(a) <(b)`, write the first to a temporary file.
* **`diff <(a) <(b)` of two failures is `diff` of two empty inputs**, which is "no difference". A
  comparison used as a check needs both producers' statuses.
* **NUL bytes cannot be held in a variable**, so `find -print0` needs the second form.

Failure-mode check: **if this command printed nothing because it failed, how would the script know?**

## `>` truncates before the command starts: write to a new file, then rename it [R:a-redirect-empties-its-target-first]

> Partly held by lint:SC2094 + pack-test:test:leaves-nothing-behind.sh where the controls pack is installed; a real file written in place, and `cmd file | tee file` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, REDIRECTION; ShellCheck SC2094 and SC2069 -- read, and the examples run on bash 5.2.21, 2026-12-21.

The shell opens the redirections, left to right, and then runs the command.

* **Never name one file on both sides.** That includes the hidden forms: `grep -v x f | tee f` and
  `cmd < f > f`.
* **Replace a file by renaming**, in the same folder, and only if the command succeeded:

```bash
tmp=$(mktemp "$file.XXXXXX") || exit
sort "$file" > "$tmp" && mv -- "$tmp" "$file" || { rm -f -- "$tmp"; exit 1; }
```

  A reader sees the old file or the new one, never half of either. `mktemp` makes the file private to
  you, so set the mode if others read it.
* **`sort -o f f` and `sed -i`** handle the sort and simple edits. `sed -i` exits 0 when it matched
  nothing (`[R:verdict-survives-the-channel]`).
* **Order matters**: `cmd >log 2>&1` sends both to the log. `cmd 2>&1 >log` sends errors where output
  used to go.
* **`set -o noclobber`** makes `>` refuse an existing file. Use `>|` where you mean it.

Failure-mode check: **if this is killed halfway, what is in the file?**

## A file that others `source` runs under their options, aliases and `IFS`, and must leave them as it found them [R:a-sourced-file-runs-in-the-callers-shell]

> Partly held by lint:sg:sourced-file-changes-the-caller + pack-test:test:sourced-leaves-no-trace.sh where the controls pack is installed; functions that the test does not call, and zsh is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rbenv a5a1c4d; asdf b7dd291; fzf 4603d54, 1ecfa38, 56100f0; bash-it a336f99; oh-my-bash 098e3ff; nvm b1b3a00, c5ed25a; ohmyzsh 9a67e3b3, 303ae797; direnv fc7d7d1 -- read 2026-12-23.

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

## A path another user can guess is not a temporary file: use `mktemp`, and rename into place [R:a-temporary-path-is-private]

> Partly held by lint:sg:guessable-tmp-path where the controls pack is installed; a name built from parts, and root writing into a folder of another user is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits fzf dd60c50, cbc11e4, f7392a8; nvm cb7b66c, f39a6cb; pi-hole c1062f43; dkms 6bd8875 -- read 2026-12-23.

```bash
t=/tmp/build.$$;  gen > "$t"             # a link there first, and gen writes through it

work=$(mktemp -d) || exit                # mode 700, a name nobody knew
trap 'rm -rf -- "${work:?}"' EXIT
gen > "$work/out" && mv -- "$work/out" "$dest/"
```

* **One `mktemp -d` for each run**, and every other name inside it. That also ends the clash between two runs.
* **`$$` is not a secret.** Process numbers are small and visible.
* **Do not count on the kernel.** With `fs.protected_symlinks=1` Linux refuses a stranger's link in `/tmp`. In a
  shared folder without the sticky bit root wrote through it.
* **Check that it worked.** With `t=$(mktemp)` and no check, a full disk leaves `t` empty.
* **Testing for a link and then writing is two steps.** Write the new file elsewhere and rename it. A rename
  replaces a link and does not follow it.
* **As root, do not write into a folder that a service owns.** Its account can swap the file. Do that step as
  the service's user.
* **For an atomic rename, make it in the target's folder**: `mktemp "$dest/.new.XXXXXX"`.
* **`mktemp` gives mode 600.** Set the mode you want before the move.
* **Always write the template with six X** and no suffix. BSD, GNU and busybox agree on little more.

Failure-mode check: **who else can create this name before the script does?**

Removing it again is `[R:cleanup-lives-in-an-exit-trap]`.

## `[ a > b ]` writes a file, `((n++))` can fail, and `08` is not a number [R:a-test-operator-is-not-arithmetic]

> Partly held by lint:SC2071 + lint:sg:arithmetic-as-a-statement + lint:sg:date-part-in-arithmetic where the controls pack is installed; `[[ $a > $b ]]` with two variables, and a value such as `08` held in a variable is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC2071 and SC2080; bash(1) 5.2, CONDITIONAL EXPRESSIONS and ARITHMETIC EVALUATION -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on dash 0.5.12, 2026-12-23.

| You wrote | What it does | Write |
|---|---|---|
| `[ "$a" > 9 ]` | creates a file named `9`, true | `[ "$a" -gt 9 ]` |
| `[[ $a > 9 ]]` | compares as text | `(( a > 9 ))` |
| `((n++))` | status 1 when `n` was 0 | `n=$((n+1))` |
| `$((08 + 1))` | error: 08 is octal | `$((10#$x + 1))` |

* **`(( ))` returns 1 when the result is 0.** That is right in an `if` and wrong as a statement
  under `set -e`.
* **`010` is worse than `08`**, because it is accepted and means 8. Months, days and version parts come
  zero-padded.
* **`10#` is not in `sh`.** dash refuses it. There take the zero off first: `${x#0}`.
* **There are no fractions.** `$((1/2))` is 0. Do money and ratios elsewhere, in whole units
  (`[R:money-is-not-a-float]`).
* **Check that a value is a number before comparing it.** `[ "$x" -gt 9 ]` on an empty value prints an
  error and is false, so a guard written that way lets it through.

Failure-mode check: **is this comparing numbers or text, and what is its status when the answer is zero?**

## Use only the options that every version of a tool has, or check which one is there [R:a-tool-has-many-authors]

> Partly held by lint:sg:gnu-only-option where the controls pack is installed; an option that is not on the list, and one that is accepted and does something else is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits pyenv 68918e69, a944da76; dokku 3ca6245b0; helm 98a6fc5a; asdf 5398d89; bash-it f29a195; direnv 3bb35d3; ohmyzsh 27506acc -- read 2026-12-23.

macOS has the BSD tools and Alpine has BusyBox. The names are the same and the options are not.

```text
BusyBox 1.37:  grep -P           invalid option -- 'P'
               date -d tomorrow  invalid date 'tomorrow'
               date +%N          %N               no error at all
               mktemp ./x.XXXX   Invalid argument     six X are needed
               xargs -d x        invalid option -- 'd'
               find -printf      unrecognized: -printf
```

* **Prefer the form that POSIX has**: `head -n 1`, `sed` to a new file and then `mv`, `awk` for `grep -P`.
* **Write `sed -i.bak`, with the ending attached, and delete the copy.** GNU and BusyBox take it, and
  grafana's Makefile uses it for macOS too. With no copy there is no common form: GNU takes `-i`, BSD takes
  `-i ''`, and each misreads the other's.
* **Use six or more `X` in `mktemp`**, and no `-p`. Write the folder into the template.
* **Test for the ability, not for the system**: run the option once on a known input and read the result. A
  Mac can have GNU tools, and Linux can have BusyBox.
* **Beware of the option that fails without an error.** `date +%N` printed the text `%N`, and arithmetic on
  it fails far away.
* **Run the script in CI on each system that you name**: `macos-latest`, and a container of `alpine`.
* **When a script needs many of these, use another language** (`[R:shell-stays-small-and-checked]`).

Failure-mode check: **has this line ever run on each system that the README names?**

The shell itself is `[R:the-shebang-names-the-shell-it-needs]`.

## Set `LC_ALL=C` on a command whose output, order or character classes the script depends on [R:a-tools-output-depends-on-the-locale]

> Partly held by lint:sg:locale-shaped-output + pack-test:test:under-locales.sh where the controls pack is installed; `sort`, ranges such as `[a-z]`, and the text of an error message is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits acme.sh 534a1714; testssl.sh da436e7; bats-core 3d638a9, befdb35; nvm 93da659; dkms 808ff52; pyenv d51999ad; ohmyzsh 146461f7 -- read 2026-12-23.

```bash
date +'%a %b'                       # Thu Dec, or Do Dez in German
printf 'b\nA\na\nB\n' | sort        # A B a b under C, a A b B in en_US.UTF-8
printf '%.1f' 1.5                   # 1.5: invalid number in German
case I in [a-z]) echo yes; esac     # yes in bash 3.2 under en_US.UTF-8

LC_ALL=C date +'%a %b'
```

* **`LC_ALL=C`, not `LANG=C`.** `LC_ALL` in the user's environment beats `LANG`. acme.sh sent German dates with
  `LANG=C` in front of the command.
* **Set it on the one command**, not for the whole script. In `C` the text `é` has two characters, and messages
  for the user lose their language.
* **Prefer output made for programs** to a translated sentence: an exit status, `--porcelain`, `-z`, `date +%s`.
* **`sort`, `comm`, `join` and `uniq` in one pipeline need one order.** `comm` over a list that was sorted in
  another locale gives wrong lines.
* **In a pattern that guards something, set `LC_ALL=C` first.** `[a-z]` can take in capitals, as in
  the bash 3.2 of macOS. `[[:lower:]]` and `[[:alnum:]]` take in `é` and `ж` under UTF-8, so
  they are for text and not for a guard.
* **Run the tests once under another language**: `LC_ALL=de_DE.UTF-8`, and `tr_TR.UTF-8` if you change case.

Failure-mode check: **what does this command print on a machine set to German?**

A `git` or `stat` that differs between systems is `[R:the-shebang-names-the-shell-it-needs]`.

## A variable inside a `sed`, `grep` or `[[ =~ ]]` pattern is read as a pattern: match it literally [R:a-value-in-a-pattern-is-a-pattern]

> Partly held by lint:SC2295 + lint:sg:value-as-a-grep-pattern + lint:sg:value-in-a-sed-script where the controls pack is installed; a pattern held in a variable, and `awk -v` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nvm 03f74a8, ed2de88; acme.sh 4756183e; pi-hole a3e32d9a, 70f2b26c; git c5fdd6e33 -- read 2026-12-23.

```bash
grep "v20.1.1" list                    # also finds v20.111.1
grep -xF -- "v20.1.1" list             # the line that is exactly this

sed "s/1/$v/" f                        # v=a&b gives a1b; v=a/b and v='a\1b' are errors
new=$v awk '/^X=/ { print "X=" ENVIRON["new"]; next } { print }' f
```

* **`grep -F` for a value**, with `-x` when it is the whole line, and `--` before it. Refuse an empty value,
  which finds every line, and one with a newline, which is two patterns.
* **Compare in the shell where you can**: `[ "$a" = "$b" ]`, or `case $line in "$key"=*)` with the value quoted.
* **Quote the variable inside `[[ ]]` and `${ }`**: `[[ $x == "$v" ]]`, `[[ $x =~ "$v" ]]`, `${path#"$dir"}`.
  Without the quotes it is a pattern. ShellCheck reports the last one (SC2295).
* **Do not build a `sed` replacement from a value.** `&`, the backslash, the delimiter and a newline all count.
  Pass the value to `awk` through the environment. `awk -v v="$x"` reads backslashes.
* **Do not guard a rewrite with hope.** Write to a new file and move it only when the command succeeded
  (`[R:a-redirect-empties-its-target-first]`).
* **Test with a value that holds `. * [ & / \` and a space.**

Failure-mode check: **if this value were `.*`, or `a/b&c`, what would the line match or write?**

The same mistake with a whole command is `[R:never-build-a-command-from-text]`, and in SQL
`[R:a-value-is-bound-never-spliced]`.

## Print a value with `printf '%s\n'`: `echo` reads some of them as options or escapes [R:a-value-is-printed-with-printf]

> Partly held by lint:SC2059 + lint:SC3037 + lint:sg:echo-of-a-value where the controls pack is installed; a backslash in a value in the middle of an `echo` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits acme.sh 3288c35c, 4756183e; dehydrated 4aa48d3; dkms adc1c43; ohmyzsh a7f4e499; nvm f7280d1; testssl.sh 37dbe14 -- read 2026-12-23.

| `v` holds | `echo "$v"` in bash | in dash, zsh | `printf '%s\n' "$v"` |
|---|---|---|---|
| `a\nb` | `a\nb` | two lines | `a\nb` |
| `-n` | nothing | nothing | `-n` |

* **`printf '%s\n' "$v"` for any value**: JSON, a path, a password, a line of a file you are rewriting.
  `echo "literal words"` is fine.
* **Never put the value in the format.** `printf "$v"` with `100%d` prints `1000`. ShellCheck reports that one
  (SC2059).
* **`echo -e` and `echo -n` are not in every shell**, and under `sh` some print the `-e`. Write the escapes
  in the format of `printf`.
* **bash can be switched**: under `shopt -s xpg_echo` it reads the escapes too.
* **Test under dash.** On a developer's bash the bug does not show.
* **A secret still leaks if `printf` is a program.** In mksh and OpenBSD's `sh` it is not built in, so the value
  stands in the process list. nvm uses `print` there.

Failure-mode check: **what is printed when this value is `-n`, and when it holds `\n`?**

ShellCheck does not report `echo "$v"` under a bash first line. Splitting is `[R:quote-every-expansion]`.

## A pattern that matches nothing is passed on as itself: decide what no files means [R:an-unmatched-glob-is-its-own-text]

> Partly held by lint:sg:glob-loop-untested + pack-test:test:empty-folder.sh where the controls pack is installed; a pattern passed straight to a command is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, Pathname Expansion, shopt nullglob and failglob -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **In a loop, test before use.** It is right in every shell and changes nothing else:

```bash
for f in ./*.log; do
    [ -e "$f" ] || continue
    ...
done
```

* **When files must exist, `shopt -s failglob`** makes an unmatched pattern an error and the command
  does not run. That is the right default for a check: no input is not a pass.
* **Set `nullglob` around the one line that needs it**, filling an array, and never for a script. With
  it, `ls *.log`, `cat *.log` and `grep x *.log` with no match lose their argument, and the last two
  wait on standard input.
* **Say what zero means.** A test runner that found no tests, or a gate that found no files, should fail
  or say so (`[R:a-loop-over-nothing-is-not-a-pass]`).
* **Write `./*.log`, not `*.log`**, so a name that starts with `-` cannot become an option
  (`[R:a-filename-can-be-anything]`).

Failure-mode check: **what does this line do in an empty folder?**

## Clean up in one `trap ... EXIT`, set as soon as there is something to clean [R:cleanup-lives-in-an-exit-trap]

> Partly held by lint:SC2064 + lint:sg:mktemp-without-trap + pack-test:test:leaves-nothing-behind.sh where the controls pack is installed; a background process that nobody stops, and a trap that forgets one of two files is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, trap -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits dokku 8d6a2d3a9; bats-core 87380dc, read 2026-12-23.

```bash
work=$(mktemp -d) || exit
trap 'rm -rf -- "${work:?}"' EXIT
```

* **Set it on the next line** after the thing exists. Single quotes, so the variable is read when the
  trap runs.
* **One trap per signal.** A second `trap ... EXIT` replaces the first, so a script with several things
  to clean calls one `cleanup` function and adds to that.
* **A function that sets a trap replaces its caller's.** Give it a subshell for a body,
  `helper() ( trap ... EXIT; ... )`, and both run. A Dokku helper had left a key file in `/tmp` on every
  call (8d6a2d3a9).
* **It runs on `exit`, on a `set -e` stop and, in bash, on Ctrl-C and SIGTERM.** Under dash a signal
  skips it, so an `sh` script also needs `trap 'exit 143' TERM` and `trap 'exit 130' INT`. Nothing
  runs on SIGKILL or a power cut, so the next start must cope with leftovers.
* **The script keeps its exit status**, unless the trap calls `exit` itself. Do not.
* **Kill what you started, by its id**: `kill "$pid"`, never by name, which also hits someone else's
  process. Then `wait` for it.
* **A subshell does not run its parent's trap**, and `exec` replaces the script, so the trap never runs.

Failure-mode check: **if line three fails, what is left behind?**

## `curl` exits 0 on a 404: use `--fail`, and never run or install what arrived half-way [R:curl-calls-an-error-page-a-success]

> Partly held by lint:sg:curl-without-fail + lint:sg:download-piped-to-shell where the controls pack is installed; a sign-in page sent with status 200, and options held in a variable is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nvm 11370fe, cac4c8d; bash-it 7a83c56; dehydrated 2d6cb75 -- read 2026-12-23.

| Command | On a 404 | When the line drops |
|---|---|---|
| `curl -s url -o f` | status 0, `f` is the error page | status 18, `f` is a part |
| `curl -sf url -o f` | status 22, no file | status 18, `f` is a part |
| `curl -sf url \| sh` | `sh` runs nothing, status 0 | **runs the part**, status 0 |

```bash
curl -fsSL --retry 3 --max-time 60 -o "$work/x" "$url" || exit
echo "$sha256  $work/x" | sha256sum -c - || exit
mv -- "$work/x" "$dest"
```

* **`-f` always**, and `-S` beside `-s` so that the reason is still printed. `--fail-with-body` keeps the
  server's text when you need it.
* **Download to a temporary name, check, then rename.** nvm had written straight over the installed files, and
  a dropped line left half a program and the message that all was well.
* **Compare a checksum that came another way** than the file did. A login page sent with status 200 passes `-f`.
* **`wget` fails on a 404 and leaves an empty file** under `-O`.
* **If people will pipe your installer into a shell, put it all in a function** and call that on the last line.
* **Give it a limit**: with no `--max-time` it can wait for hours. For a large file use `--speed-limit 1000
  --speed-time 30`, since `--max-time` also ends a download that is going well.

Failure-mode check: **if the server sends a login page with this name, what does the script do with it?**

The status lost in the pipe is `[R:a-pipeline-reports-its-last-command]`.

## `set -e` is off inside anything whose status is tested, all the way down [R:errexit-is-off-inside-a-condition]

> Partly held by lint:SC2310 + lint:SC2311 where the controls pack is installed; a function of a file that ShellCheck cannot follow, and `set -e` that the caller switched on is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, SHELL BUILTIN COMMANDS, set -e, and shopt inherit_errexit; ShellCheck SC2310 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23.

`set -e` is a backstop, not error handling. It is ignored in the test of an `if`, `while` or
`until`, before `&&` or `||`, after `!`, and in every command of a pipeline but the last. Inside a
function called there it is ignored for the **whole body**, and setting it again has no effect.

```bash
set -e
deploy() { build; upload; }
deploy || echo "failed"      # build fails, upload runs anyway
```

* **Handle a failure where it happens.** Write `build || return` inside the function; that works
  however the function is called.
* **To test a function, run it plainly and test its result afterwards**, or make it a script of its
  own: `if bash deploy.sh` runs under that script's own `set -e`.
* **In bash a command substitution does not inherit it.** `x=$(false; echo still ran)` runs on. Bash 4.4 and
  later stop there with `shopt -s inherit_errexit`. dash and zsh stop by themselves, and busybox `sh` runs on
  with no such option, so the same script behaves in two ways.
* **In a script that reports several failures, leave `set -e` off.** Record each status and exit
  non-zero at the end. Say so at the top of the file, so nobody adds it.

ShellCheck reports this only with `enable=check-set-e-suppressed`.

Failure-mode check: **is anything on the call path testing this function's status?**

## Pass values as arguments, never pasted into a string that a shell will run [R:never-build-a-command-from-text]

> Partly held by lint:SC2029 + lint:sg:eval-of-a-value + lint:sg:shell-c-with-a-value where the controls pack is installed; arithmetic on a value, a sourced settings file, and text run by `trap`, cron or `watch` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Google Shell Style Guide, Eval; bash(1) 5.2, OPTIONS, -c, and Parameter transformation -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits acme.sh 99b153c2, b90c487c; dokku e9dc76a02; pi-hole e001c874, read 2026-12-23.

```bash
bash -c "process $f"                     # f is now code
bash -c 'process "$1"' _ "$f"            # f is a value; _ fills $0
find . -exec sh -c 'process "$1"' _ {} ';'
```

* **No `eval`.** For a command in pieces use an array (`[R:quote-every-expansion]`). For a variable
  chosen by name use an associative array or `declare -n`.
* **`ssh host cmd "$x"` is text too.** ssh joins its arguments with spaces and the remote shell parses the
  result again. Quote for it with `${x@Q}` or `printf %q` when the far shell is bash, or send the
  value on standard input.
* **Reading a file with `.` or `source` runs it.** Do that only with files you wrote. Read settings from
  others line by line, and take only the names you know: a key called `PATH` or `BASH_ENV` is also code.
  acme.sh (99b153c2), Dokku (e9dc76a02) and Pi-hole (e001c874) each ran values that came from outside.
* **`trap`, `xargs sh -c`, `watch`, `su -c`, cron and CI templating** all run strings. A CI expression
  pasted into a script body is the same hole: put it in the environment and read `"$VAR"`.
* **Arithmetic evaluates its text.** `$((x))` and `[[ $x -eq 1 ]]` can run code from an array subscript in
  `x`, so check that it is digits first.
* **Quoting protects the parse, not the meaning.** `--` still matters
  (`[R:a-filename-can-be-anything]`).

Failure-mode check: **who can choose this value, and how many shells will read it?**

## Quote every expansion, and keep a list in an array, never in a string [R:quote-every-expansion]

> Partly held by lint:SC2086 + lint:SC2046 + lint:sg:for-over-a-string where the controls pack is installed; a list kept in one string and passed on is held by this instruction alone, and without the pack so is the whole rule.

> Written down from bash(1) 5.2, Word Splitting and Pathname Expansion; ShellCheck SC2086 and SC2068; Google Shell Style Guide, Arrays -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57 and commits direnv f57cba6, 5dc605c, 2026-12-23.

An unquoted expansion is a request to split and glob. It is almost never the request you meant.

* **`"$x"`, `"$(cmd)"`, `"${a[@]}"` and `"$@"`**, everywhere. `$@` and `$*` unquoted split again;
  `"$*"` joins everything into one word. Only `"$@"` passes arguments on as they came.
* **An empty unquoted value disappears.** `[ $x = a ]` becomes a syntax error, and `[ -n $x ]` is
  **true** when `x` is empty.
* **A list is an array:**

```bash
opts="--name 'my file'"; cmd $opts            # the quotes are passed as characters
opts=(--name "my file"); cmd "${opts[@]}"     # two arguments, as written
```

* **Read lines into an array** with `mapfile -t files < <(cmd)`, not `files=($(cmd))`, and mind what
  that does to the status (`[R:a-process-substitution-loses-its-exit]`).
* **Before bash 4.4 an empty array is an error under `set -u`**, on macOS for example. There write
  `${a[@]+"${a[@]}"}`. direnv had to (f57cba6, 5dc605c).
* **Splitting on purpose is rare enough to mark**: a `# shellcheck disable=SC2086` with its reason.
  ShellCheck does not report `for x in $list`.

Failure-mode check: **what does this line do if the value holds a space, a `*`, or nothing?**

## Shell is for short glue: ShellCheck every script, and rewrite one that has grown logic [R:shell-stays-small-and-checked]

> Partly held by lint:sg:disable-without-a-reason + pack-test:test:check-shell-in-a-repo.sh where the controls pack is installed; whether a script holds logic that belongs in a program is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Google Shell Style Guide, When to use Shell; ShellCheck 0.9.0, run over one bad example of each rule in this set -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run of ShellCheck 0.11.0, 2026-12-23.

* **Run `shellcheck` on every script, in the same gate as the other linters.** Turn on the two optional
  checks that matter, in `.shellcheckrc`:

```
enable=check-set-e-suppressed
enable=check-extra-masked-returns
```

* **Never write `shell=bash` in `.shellcheckrc`.** It is believed before the first line of the script, so a
  bashism in a `#!/bin/sh` file is no longer reported.
* **Suppress one line at a time, with a reason**: `# shellcheck disable=SC2086 # split on purpose`.
* **A clean run is not a correct script.** It does not see `eval`, a missing tool, an empty folder, a
  loop that ran zero times, or `pipefail` turning a `grep -q` match into a failure.
* **Google's limit is 100 lines, or any control flow that is not straightforward.** Past that, rewrite now,
  while it is short. Sooner if it needs nested data, JSON beyond one `jq` call, fractions, parallel jobs
  with results, or recovery halfway through.
* **Start every bash script the same way**: the shebang, `set -uo pipefail`, and either `set -e` or a line
  saying why not (`[R:errexit-is-off-inside-a-condition]`).
* **Put the body in `main` and call it on the last line** with `main "$@"; exit`, so an edit to the file
  during a long run cannot change what runs next.

Failure-mode check: **could a colleague say what this script does if its fifth command fails?**

## A script that uses bash says so, is run as bash, and has Unix line endings [R:the-shebang-names-the-shell-it-needs]

> Partly held by lint:SC3010 + lint:SC1017 + lint:sg:sh-runs-a-script where the controls pack is installed; a caller that is no shell script, such as `package.json` or cron is held by this instruction alone, and without the pack so is the whole rule.

> Written down from ShellCheck SC3010, SC3040 and SC3043; Google Shell Style Guide, Which Shell to Use -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`#!/usr/bin/env bash`** when the script uses anything bash adds. `#!/bin/sh` is a promise to use
  only POSIX, and ShellCheck then holds you to it.
* **`sh script` ignores the shebang.** Call it as `bash script` or run the file itself. Check the
  callers: `package.json`, `Makefile` (whose recipes use `/bin/sh`), Docker `RUN`, cron, CI steps.
* **A bashism inside a condition fails quietly.** The error goes to stderr and the test is just false.
* **Know which bash.** macOS ships 3.2, with no `mapfile`, no associative arrays and no
  `inherit_errexit`. Check `BASH_VERSINFO` at the top if you need more.
* **`grep`, `sed -i`, `date -d`, `readlink -f` and `stat` differ too**, between GNU, BSD and BusyBox. The
  shell is the smaller half of portability (`[R:a-tool-has-many-authors]`).
* **A CRLF in the first line asks for an interpreter that does not exist**, and the message names the
  script. Pin the endings (`[R:pin-eol-for-executable-text]`).

Failure-mode check: **which program will run this file on each machine it is meant for?**

## Choose a download by what the system's programs are, not by `uname -m` [R:uname-names-the-kernel]

> Partly held by lint:sg:architecture-from-uname-alone where the controls pack is installed; a script that looks at more than `uname` and still decides wrongly is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nvm 779a34e; rustup bd08d35a; Homebrew install 3811bc4; containerd 89de113de, for the same mistake with `/proc/cpuinfo` -- read 2026-12-23.

`uname -m` answers for the kernel. The programs on the disk can be of another kind.

```bash
setarch i686 uname -m                    # i686, on a 64-bit system
od -An -tx1 -j4 -N1 /bin/sh              # 02: a 64-bit program. 01 is 32-bit
```

* **On Linux, read a program that is certainly there.** The fifth byte of an ELF file says 32 or 64 bits,
  and nvm reads it that way. A Raspberry Pi can have a 64-bit kernel with 32-bit programs.
* **On macOS, ask `sysctl hw.optional.arm64`.** A shell under Rosetta makes `uname -m` say `x86_64` on an
  ARM machine.
* **Find the C library as well.** Alpine has musl, and a program built for glibc fails there with "not
  found".
* **Run the program once after the download**, with `--version`, before it replaces the old one.
* **Let the user name the target**, with an option or a variable, and stop with a message for one you do not
  know.

Failure-mode check: **what would this script install in a 32-bit container on a 64-bit machine?**

Tools with one name and several authors are `[R:a-tool-has-many-authors]`.

<!-- relearn:generated v0.9.0 sha256=25feed0e1a6578356caba477ebef665e6fc99c2ddfa8fe4eb6438e0408eeee7a rules=R:a-command-in-a-loop-eats-its-input,R:a-declaration-hides-its-commands-exit,R:a-destructive-path-is-proved-non-empty,R:a-failed-cd-stops-the-script,R:a-filename-can-be-anything,R:a-function-returns-its-last-commands-status,R:a-lock-is-taken-in-one-step,R:a-loop-over-nothing-is-not-a-pass,R:a-piped-loop-runs-in-a-subshell,R:a-pipeline-reports-its-last-command,R:a-process-substitution-loses-its-exit,R:a-redirect-empties-its-target-first,R:a-sourced-file-runs-in-the-callers-shell,R:a-temporary-path-is-private,R:a-test-operator-is-not-arithmetic,R:a-tool-has-many-authors,R:a-tools-output-depends-on-the-locale,R:a-value-in-a-pattern-is-a-pattern,R:a-value-is-printed-with-printf,R:an-unmatched-glob-is-its-own-text,R:cleanup-lives-in-an-exit-trap,R:curl-calls-an-error-page-a-success,R:errexit-is-off-inside-a-condition,R:never-build-a-command-from-text,R:quote-every-expansion,R:shell-stays-small-and-checked,R:the-shebang-names-the-shell-it-needs,R:uname-names-the-kernel -- DO NOT EDIT; regenerate with `relearn build` -->
