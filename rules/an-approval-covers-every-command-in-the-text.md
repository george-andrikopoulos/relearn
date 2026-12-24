+++
tag = "R:an-approval-covers-every-command-in-the-text"
title = "Approve a command line by all of the commands in it, or ask"
error_class = "Matching a command line against an allowlist by its first words, so whatever follows a newline, an operator or a wrapper runs with an approval that nobody gave"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits Roo-Code 9d434c2db; continue bbb72d13b; gemini-cli 3e349a221, 2a52611e7; block/goose e0494d1d9, for the newline that `cmd.exe` drops -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::command::Approved + pack-test:approvals + pack-detector:approved-by-its-first-words", uncovered = "whether an approved program starts others that nobody approved", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed the match, and a fourth the difference between the text approved and the text that ran. The example ran on Node 24, and only the matching was run."
+++

An allowlist that says `git status` means that command. A shell reads the text after it as well.

```js
const byPrefix = (c) => allowed.some((a) => c === a || c.startsWith(a + " "));   // allowed: git status, ls
// all four are approved:
// "git status && rm -r x"    "git status \nrm -r x"    "ls $(rm -r x)"    "ls > /etc/x"
```

* **Split the line the way the shell does**, with a real parser for that shell, and require every part to be
  allowed: after `;`, `&&`, `|`, `&` and a newline, and inside `$( )` and backquotes.
* **Ask when the text does not parse**, or uses something the parser does not know. Refusing is the default.
* **Look through wrappers**: `bash -c`, `env`, `sudo`, `xargs`, `find -exec`. An allowed wrapper allows
  everything.
* **Look at the options and at what stands before the command.** `git diff --output=f`, `sort -o f` and
  `find -delete` write, and `PATH=. ls` ran another `ls`. Allow the options you know and ask for the rest.
* **Treat a redirect as a write.** `ls > file` is no longer a reading command.
* **Better, take a program and a list of arguments, with no shell.** Then the first word is the command.
* **Show and record exactly the text that will run.** If the shell reads less or more than the person did,
  the approval was for something else.

Failure-mode check: **which program in this line did the allowlist never look at?**

Building the line is `[R:never-build-a-command-from-text]`.
