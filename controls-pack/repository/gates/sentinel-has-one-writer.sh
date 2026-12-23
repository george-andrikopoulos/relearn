#!/usr/bin/env bash
# [R:wired-artifact]: a script decides that another program succeeded by looking for a text, and a second
# tracked script writes that text too, or the text is not a sentinel at all: a date, or a word such as `done`.
# Such a check is green on a run that failed.
# Usage: sentinel-has-one-writer.sh [PATHSPEC ...]      (default: *.sh *.bash .githooks/* .github/workflows/*)
# It reads `if grep ... TEXT`, `grep ... TEXT && ` and `grep ... TEXT ||` with a quoted fixed TEXT that ends in a word
# such as COMPLETE, DONE, OK, PASS or READY.
# 0 clean / 1 a finding / 2 could not check. Accept one on its line: `# written-by: which line, and when it does not`
set -u
[ $# -gt 0 ] || set -- '*.sh' '*.bash' '.githooks/*' '.github/workflows/*'
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
status=0
while IFS= read -r hit; do
  file=${hit%%:*}; rest=${hit#*:}; line=${rest%%:*}; code=${rest#*:}
  [[ $code == *written-by:* ]] && continue
  # A date or a time as proof: the header of any run holds it.
  if grep -qE 'grep[^|;&]*["'\''^ ](\$\((date|today)[^)]*\)|\$\{?(today|TODAY|now|NOW|date|DATE)\}?)"' <<<"$code" && ! grep -qE 'grep[^|;&]*[A-Z]{3,}[-_][A-Z]{3,}' <<<"$code"; then
    echo "$file:$line: a date is the proof of success, and every run writes a date"; status=1; continue; fi
  text=$(sed -nE 's/.*grep( -[A-Za-z]+)*( -e)? *["'\'']\^?([^"'\''$]+).*/\3/p' <<<"$code")
  [[ $text =~ ^[A-Z][A-Z0-9]+([-_][A-Z0-9]+)+ ]] || continue
  text=${BASH_REMATCH[0]}
  # A name such as REGISTRY_URL is a setting, and no claim that something succeeded.
  [[ $text =~ (COMPLETED?|DONE|OK|SUCCESS|PASS|PASSED|FINISHED|READY)$ ]] || continue
  writers=$(git grep -nE -e "(echo|printf|print|say|write|cat)[^|]*$text" -- ':!*.md' ':!*.txt' ':!*.log' | grep -vE 'grep|^[^:]+:[0-9]+: *(#|//)' | sort -u)
  n=$(grep -c . <<<"$writers")
  [ "$n" -le 1 ] || { echo "$file:$line: $n lines write $text, so finding it does not say which one ran:"; sed -E 's/^([^:]+:[0-9]+):.*/  \1/' <<<"$writers"; status=1; }
done < <(git grep -nE -e '(\b(if|while|until)\b.*\bgrep\b|\bgrep\b[^|]*(&&|\|\|))' -- "$@" | grep -vE '^[^:]+:[0-9]+: *#')
exit $status
