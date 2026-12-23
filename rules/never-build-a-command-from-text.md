+++
tag = "R:never-build-a-command-from-text"
title = "Pass values as arguments, never pasted into a string that a shell will run"
error_class = "Putting a variable inside `eval`, `bash -c`, `ssh host` or a `find -exec sh -c` string, so a value holding `;`, a quote or `$(...)` becomes code -- a broken command on a good day and someone else's command on a bad one"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "Google Shell Style Guide, Eval; bash(1) 5.2, OPTIONS, -c, and Parameter transformation -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits acme.sh 99b153c2, b90c487c; dokku e9dc76a02; pi-hole e001c874, read 2026-12-23"
status = { kind = "partial", by = "lint:SC2029 + lint:sg:eval-of-a-value + lint:sg:shell-c-with-a-value", uncovered = "arithmetic on a value, a sourced settings file, and text run by `trap`, cron or `watch`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: x set to `a; echo INJ` ran its second half when pasted into `sh -c` and printed as text when passed as an argument."
+++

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
