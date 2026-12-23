+++
tag = "R:a-value-in-a-pattern-is-a-pattern"
title = "A variable inside a `sed`, `grep` or `[[ =~ ]]` pattern is read as a pattern: match it literally"
error_class = "Putting a path, a version, a domain or a user's value into the text of a regular expression or a `sed` replacement, where its dots, brackets, `&`, `/` and backslashes have a meaning, so it matches the wrong line or the command fails"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits nvm 03f74a8, ed2de88; acme.sh 4756183e; pi-hole a3e32d9a, 70f2b26c; git c5fdd6e33 -- read 2026-12-23"
status = { kind = "partial", by = "lint:SC2295 + lint:sg:value-as-a-grep-pattern + lint:sg:value-in-a-sed-script", uncovered = "a pattern held in a variable, and `awk -v`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed it, and git a nearby case. In nvm, version 20.1.1 was found as v20.111.1. In acme.sh a saved value with a backslash and a digit made sed fail after the file had been emptied. Both were reproduced with GNU grep and sed on bash 5.2."
+++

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
