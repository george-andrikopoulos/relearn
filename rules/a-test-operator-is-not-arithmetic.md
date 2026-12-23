+++
tag = "R:a-test-operator-is-not-arithmetic"
title = "`[ a > b ]` writes a file, `((n++))` can fail, and `08` is not a number"
error_class = "Comparing numbers with `>` inside `[ ]`, which creates a file and is always true, or inside `[[ ]]`, which compares text so 10 is less than 9 -- counting with `((n++))` under `set -e`, which stops the script at zero -- or doing sums on a zero-padded value, which is read as octal"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2071 and SC2080; bash(1) 5.2, CONDITIONAL EXPRESSIONS and ARITHMETIC EVALUATION -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on dash 0.5.12, 2026-12-23"
status = { kind = "partial", by = "lint:SC2071 + lint:sg:arithmetic-as-a-statement + lint:sg:date-part-in-arithmetic", uncovered = "`[[ $a > $b ]]` with two variables, and a value such as `08` held in a variable", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. All four reproduced: the file was created, `[[ 10 > 9 ]]` was false, `n=0; ((n++))` ended a `set -e` script with status 1, and `$((08+1))` was an error."
+++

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
* **`10#` is not in `sh`.** dash refuses it. There take the zero off first: `${x#0}`.
* **There are no fractions.** `$((1/2))` is 0. Do money and ratios elsewhere, in whole units
  (`[R:money-is-not-a-float]`).
* **Check that a value is a number before comparing it.** `[ "$x" -gt 9 ]` on an empty value prints an
  error and is false, so a guard written that way lets it through.

Failure-mode check: **is this comparing numbers or text, and what is its status when the answer is zero?**
