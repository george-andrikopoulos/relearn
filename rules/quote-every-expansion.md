+++
tag = "R:quote-every-expansion"
title = "Quote every expansion, and keep a list in an array, never in a string"
error_class = "Writing `rm $f`, `$@` or `$(cmd)` unquoted, so the value is split at spaces and any `*` in it is expanded against the current folder -- one name becomes several, an empty one becomes no argument at all, and the command acts on files nobody named"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, Word Splitting and Pathname Expansion; ShellCheck SC2086 and SC2068; Google Shell Style Guide, Arrays -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57 and commits direnv f57cba6, 5dc605c, 2026-12-23"
status = { kind = "partial", by = "lint:SC2086 + lint:SC2046 + lint:sg:for-over-a-string", uncovered = "a list kept in one string and passed on", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: with files `a b`, `a` and `b` present and f set to `a b`, `rm $f` deleted `a` and `b` and left the file it was given."
+++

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
