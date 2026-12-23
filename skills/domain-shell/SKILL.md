---
name: domain-shell
description: "Engineering discipline for working in shell. Covers: a command in a loop eats its input; a declaration hides its commands exit; a destructive path is proved non empty; a failed cd stops the script; a filename can be anything; a function returns its last commands status; a loop over nothing is not a pass; a piped loop runs in a subshell; a pipeline reports its last command; a process substitution loses its exit; a redirect empties its target first; a test operator is not arithmetic; an unmatched glob is its own text; cleanup lives in an exit trap; errexit is off inside a condition; never build a command from text; quote every expansion; shell stays small and checked; the shebang names the shell it needs"
---

# domain: shell rules

## A command inside `while read` shares its standard input and can swallow the rest of the list [R:a-command-in-a-loop-eats-its-input]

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

ShellCheck holds the first by default. The second needs `enable=check-extra-masked-returns`.

Failure-mode check: **if this command printed nothing and failed, what would the variable hold?**

## Before `rm -rf` under a variable, prove the variable is not empty [R:a-destructive-path-is-proved-non-empty]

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

## A script that checks things fails when it found nothing to check, or a tool it needs is missing [R:a-loop-over-nothing-is-not-a-pass]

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

> Written down from bash(1) 5.2, Pipelines and shopt lastpipe; ShellCheck SC2030 and SC2031; Google Shell Style Guide, Pipes to While -- read, and the examples run on bash 5.2.21, 2026-12-21.

Each command in a pipeline runs in its own subshell. Nothing it sets comes back.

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

> Written down from bash(1) 5.2, Pipelines and SIGPIPE; ShellCheck SC2312 -- read, and the examples run on bash 5.2.21, 2026-12-21.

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
  `st=("${PIPESTATUS[@]}")`. Any command in between replaces it.
* **Do not answer 141 with `|| true`.** That hides the producer's real failures as well.

Failure-mode check: **if the first command of this pipeline failed, which line would notice?**

## The command inside `<(...)` can fail and nothing sees it: capture it, or `wait` for it [R:a-process-substitution-loses-its-exit]

> Written down from bash(1) 5.2, Process Substitution; ShellCheck SC2312 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21.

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

  It must be the next command, since `$!` is only the most recent one. With two substitutions on a line,
  as in `diff <(a) <(b)`, write the first to a temporary file.
* **`diff <(a) <(b)` of two failures is `diff` of two empty inputs**, which is "no difference". A
  comparison used as a check needs both producers' statuses.
* **NUL bytes cannot be held in a variable**, so `find -print0` needs the second form.

Failure-mode check: **if this command printed nothing because it failed, how would the script know?**

## `>` truncates before the command starts: write to a new file, then rename it [R:a-redirect-empties-its-target-first]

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

## `[ a > b ]` writes a file, `((n++))` can fail, and `08` is not a number [R:a-test-operator-is-not-arithmetic]

> Written down from ShellCheck SC2071 and SC2080; bash(1) 5.2, CONDITIONAL EXPRESSIONS and ARITHMETIC EVALUATION -- read, and the examples run on bash 5.2.21, 2026-12-21.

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
* **There are no fractions.** `$((1/2))` is 0. Do money and ratios elsewhere, in whole units
  (`[R:money-is-not-a-float]`).
* **Check that a value is a number before comparing it.** `[ "$x" -gt 9 ]` on an empty value prints an
  error and is false, so a guard written that way lets it through.

Failure-mode check: **is this comparing numbers or text, and what is its status when the answer is zero?**

## A pattern that matches nothing is passed on as itself: decide what no files means [R:an-unmatched-glob-is-its-own-text]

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

## `set -e` is off inside anything whose status is tested, all the way down [R:errexit-is-off-inside-a-condition]

> Written down from bash(1) 5.2, SHELL BUILTIN COMMANDS, set -e, and shopt inherit_errexit; ShellCheck SC2310 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21.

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
* **Command substitution does not inherit it.** `x=$(false; echo still ran)` runs on. Bash 4.4 and
  later stop there with `shopt -s inherit_errexit`.
* **In a script that reports several failures, leave `set -e` off.** Record each status and exit
  non-zero at the end. Say so at the top of the file, so nobody adds it.

ShellCheck reports this only with `enable=check-set-e-suppressed`.

Failure-mode check: **is anything on the call path testing this function's status?**

## Pass values as arguments, never pasted into a string that a shell will run [R:never-build-a-command-from-text]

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

> Written down from bash(1) 5.2, Word Splitting and Pathname Expansion; ShellCheck SC2086 and SC2068; Google Shell Style Guide, Arrays -- read, and the examples run on bash 5.2.21, 2026-12-21.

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
* **Splitting on purpose is rare enough to mark**: a `# shellcheck disable=SC2086` with its reason.

Failure-mode check: **what does this line do if the value holds a space, a `*`, or nothing?**

## Shell is for short glue: ShellCheck every script, and rewrite one that has grown logic [R:shell-stays-small-and-checked]

> Written down from Google Shell Style Guide, When to use Shell; ShellCheck 0.9.0, run over one bad example of each rule in this set -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **Run `shellcheck` on every script, in the same gate as the other linters.** Turn on the two optional
  checks that matter, in `.shellcheckrc`:

```
enable=check-set-e-suppressed
enable=check-extra-masked-returns
```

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

> Written down from ShellCheck SC3010, SC3040 and SC3043; Google Shell Style Guide, Which Shell to Use -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`#!/usr/bin/env bash`** when the script uses anything bash adds. `#!/bin/sh` is a promise to use
  only POSIX, and ShellCheck then holds you to it.
* **`sh script` ignores the shebang.** Call it as `bash script` or run the file itself. Check the
  callers: `package.json`, `Makefile` (whose recipes use `/bin/sh`), Docker `RUN`, cron, CI steps.
* **A bashism inside a condition fails quietly.** The error goes to stderr and the test is just false.
* **Know which bash.** macOS ships 3.2, with no `mapfile`, no associative arrays and no
  `inherit_errexit`. Check `BASH_VERSINFO` at the top if you need more.
* **`grep`, `sed -i`, `date -d`, `readlink -f` and `stat` differ too**, between GNU and BSD. The shell is
  the smaller half of portability.
* **A CRLF in the first line asks for an interpreter that does not exist**, and the message names the
  script. Pin the endings (`[R:pin-eol-for-executable-text]`).

Failure-mode check: **which program will run this file on each machine it is meant for?**

<!-- relearn:generated v0.1.0 sha256=a56debc2facaee3dd10ab8d99f9d20f62c9d2bf274d5b30867d50aa12d2d9880 rules=R:a-command-in-a-loop-eats-its-input,R:a-declaration-hides-its-commands-exit,R:a-destructive-path-is-proved-non-empty,R:a-failed-cd-stops-the-script,R:a-filename-can-be-anything,R:a-function-returns-its-last-commands-status,R:a-loop-over-nothing-is-not-a-pass,R:a-piped-loop-runs-in-a-subshell,R:a-pipeline-reports-its-last-command,R:a-process-substitution-loses-its-exit,R:a-redirect-empties-its-target-first,R:a-test-operator-is-not-arithmetic,R:an-unmatched-glob-is-its-own-text,R:cleanup-lives-in-an-exit-trap,R:errexit-is-off-inside-a-condition,R:never-build-a-command-from-text,R:quote-every-expansion,R:shell-stays-small-and-checked,R:the-shebang-names-the-shell-it-needs -- DO NOT EDIT; regenerate with `relearn build` -->
