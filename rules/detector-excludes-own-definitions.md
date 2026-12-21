+++
tag = "R:detector-excludes-own-definitions"
title = "A detector excludes its own definitions from its scan"
error_class = "Writing a check that scans a corpus holding its own text, so a file scan matches itself and is muted, or a process matcher kills or waits on its own shell"
home = { kind = "global" }
created = "2026-07-22"
origin = "mined"
status = { kind = "partial", by = "hook:no-self-matching-pkill (pkill -f and pgrep -f in a Bash or PowerShell command string, judged by matching the pattern against the command's own text)", uncovered = "the rule's original half -- a scan over files matching its own source, comments or docs; ps | grep; a pattern taken from a variable; a matcher inside a script file rather than a command string", date = "2026-09-26" }
incident = "2026-07-22, twice within one hour. A model-reach detector flagged all six of the files it protected, because each contained the config-directory path the detector matched on. A deploy verifier flagged its own docstring, which described the pattern it was looking for. Neither found a real defect; both produced a red run that had to be reasoned past, which is the first step toward a run nobody reads. Ported into this library 2026-08-25."
published_incident = "Twice within one hour, two detectors flagged themselves. One scanned for a configuration path and matched every file it was written to protect, because each of them contained that path. The other matched its own docstring, which described the pattern it was looking for. Neither found a real defect, and both produced a red run that had to be reasoned past — which is the first step toward a run nobody reads, and a muted check is worse than no check at all."

[[recurrence]]
date = "2026-09-26"
incident = "fix-gateway close-out, three times in one session, in a corpus this rule's text never named: the process table. `pkill -f` with the pattern cargo fuzz, run inside `wsl.exe -- bash -lc '...'`, matched the bash process whose argv carried that same string and killed the shell running it, so the command printed nothing. An `until ! pgrep -f` wait loop on the fuzzer's binary path matched its own shell and could never finish; it hit a 300 s timeout long after the fuzzer had exited. Then a `pkill -f` written to stop that loop matched its own command line and killed itself too. The failure is not alarm fatigue here but a shell that kills itself or a wait that never ends -- the same shape, a matcher scanning a corpus that contains the matcher. The bracket idiom that defeats it was used correctly for `ps | grep` in the same session and not carried to pgrep or pkill, because the rule was read as being about files."
+++

A check whose subject matter is text it must itself contain matches itself by construction. A
linter, a secret scanner, a policy grep and a rules sweep all do. So does a process matcher,
because the process table is a corpus too.

```text
Files:          a detector for a configuration path flagged every file it protects,
                because each of them contained that path
Files:          another detector flagged its own docstring, which described its pattern
Process table:  pkill -f, run through bash -lc '...', killed the shell that ran it
Process table:  an until ! pgrep -f wait loop matched its own shell and never finished
```

* **Exclude the detector's own source, comments and docstrings from its scan.** Strip comments
  before matching. Normalise paths to placeholders, so documentation *about* a pattern is never
  read as an instance of it.
* **Fix a self-match before shipping; it is not a matter of tidiness.** An always-red check gets
  muted. A muted check is worse than no check, because the system still looks guarded. Alarm
  fatigue has negative value, not neutral: it spends the attention a real finding will need. It
  also trains the reader to skip exactly the output that will one day matter.
* **Describe a bad string instead of reproducing it.** The corpus extends past the detector's
  own file to anything that quotes the pattern for a legitimate reason. A correction note that
  explains a bad string was removed, written with that string in it, becomes a permanent false
  positive. It fires in the very sweep it was written to satisfy.
* **Where reproduction is genuinely necessary, put it where the scan excludes it by rule.** An
  exclusion by luck does not hold.
* **Write a process pattern that its own text cannot match.** `pkill -f PAT`, `pgrep -f PAT` and
  `ps | grep PAT` match the full command line of every process. That includes the shell running
  them. Its argv holds PAT verbatim whenever the command travels as a string: `bash -c`,
  `bash -lc`, `wsl.exe -- bash -lc`, `ssh host '...'`, and every agent tool that runs a command
  through a shell. There the harm is not alarm fatigue. It is a shell that kills itself, or a
  wait loop that waits on itself forever. Bracket one character: `[r]elease/frame` matches
  `release/frame` and not itself.
* **Or match something other than the full command line**: an exact process name with `pgrep -x`,
  or a PID you recorded when you started the process.

Failure-mode check: **does this check appear in its own corpus, and what does it find on a clean
tree?** For a process matcher, the clean tree is the moment before anything else is running. If
the output is not empty, the check found itself. It does not yet work, however correct its logic.
