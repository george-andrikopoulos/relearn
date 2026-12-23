+++
tag = "R:a-redirect-empties-its-target-first"
title = "`>` truncates before the command starts: write to a new file, then rename it"
error_class = "Reading and writing the same file in one command, as in `sort f > f`, which empties it before it is read -- or writing a real file in place, so an interrupted or failed run leaves it half written -- or writing `2>&1 >file`, which sends errors to the terminal"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, REDIRECTION; ShellCheck SC2094 and SC2069 -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC2094 + pack-test:test:leaves-nothing-behind.sh", uncovered = "a real file written in place, and `cmd file | tee file`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: `sort l > l` left 0 bytes, and `ls /nosuch 2>&1 >/dev/null` still wrote its error down the pipe."
+++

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
