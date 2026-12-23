+++
tag = "R:a-value-is-printed-with-printf"
title = "Print a value with `printf '%s\\n'`: `echo` reads some of them as options or escapes"
error_class = "Passing text that came from outside to `echo`, so a backslash becomes a control character under dash and zsh and a value of `-n` prints nothing, or passing it to `printf` as the format"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits acme.sh 3288c35c, 4756183e; dehydrated 4aa48d3; dkms adc1c43; ohmyzsh a7f4e499; nvm f7280d1; testssl.sh 37dbe14 -- read 2026-12-23"
status = { kind = "partial", by = "lint:SC2059 + lint:SC3037 + lint:sg:echo-of-a-value", uncovered = "a backslash in a value in the middle of an `echo`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed it, one of them because dash turned the backslashes in a JSON body into something else and the server refused the message. The outputs in the table were printed by bash 5.2 and dash 0.5.12."
+++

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
