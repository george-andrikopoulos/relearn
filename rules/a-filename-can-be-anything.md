+++
tag = "R:a-filename-can-be-anything"
title = "A file name can hold spaces, newlines and a leading dash: never parse `ls`, and end the options"
error_class = "Looping over the output of `ls` or `find` as text, or passing a name that starts with `-` straight to a command -- so a name with a space becomes two, and a file called `-rf` is read as an option"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2045 and SC2035; bash(1) 5.2, Pathname Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC2045 + lint:SC2044 + lint:sg:names-by-the-line", uncovered = "a missing `--` before a name that begins with `-`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: in a folder holding a file named `-rf` and a subfolder, `rm *` deleted the subfolder and left the file."
+++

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
