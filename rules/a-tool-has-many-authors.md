+++
tag = "R:a-tool-has-many-authors"
title = "Use only the options that every version of a tool has, or check which one is there"
error_class = "Using a GNU option of `sed`, `date`, `mktemp`, `readlink`, `grep` or `xargs` in a script that also runs on macOS or Alpine, where another program has the same name"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits pyenv 68918e69, a944da76; dokku 3ca6245b0; helm 98a6fc5a; asdf 5398d89; bash-it f29a195; direnv 3bb35d3; ohmyzsh 27506acc -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:gnu-only-option", uncovered = "an option that is not on the list, and one that is accepted and does something else", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Seven projects had fixed it. The BusyBox results ran on 1.37.0. No BSD or macOS tool was run: those are from the commits."
+++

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
