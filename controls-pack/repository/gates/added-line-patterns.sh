#!/usr/bin/env bash
# One line that shows a mistake, for the rules named in patterns.tsv.
# Usage: added-line-patterns.sh [BASE]     with BASE: the lines that BASE..HEAD adds. Without: every tracked line
# 0 clean / 1 a finding / 2 could not check. The allow word on the line, with a reason after it, accepts it.
# [R:detector-excludes-own-definitions]: the folder of this script is left out, so it cannot find its own patterns.
set -u
here=$(cd "$(dirname "$0")/.." && pwd -P); list=${PATTERNS:-$here/gates/patterns.tsv}
[ -r "$list" ] || { echo "cannot check: no patterns.tsv" >&2; exit 2; }
root=$(git rev-parse --show-toplevel 2>/dev/null) && cd "$root" || { echo "cannot check: not a git checkout" >&2; exit 2; }
own=(); case $here/ in "$(pwd -P)"/*) own=(":!${here#"$(pwd -P)"/}") ;; esac
if [ $# -gt 0 ]; then git rev-parse -q --verify "$1^{commit}" >/dev/null || { echo "cannot check: no commit $1" >&2; exit 2; }; fi
work=$(mktemp -d) || exit 2; trap 'rm -rf "$work"' EXIT
status=0 rows=0
while IFS=$'\t' read -r name tag specs allow pattern message; do
  case $name in ''|'#'*) continue ;; esac
  rows=$((rows + 1)); read -ra spec <<<"$specs"
  if [ $# -gt 0 ]; then
    hits=$(git diff -U0 --no-color "$1" HEAD -- "${spec[@]}" "${own[@]}" | awk '
      /^\+\+\+ / { f = substr($0, 7); next } /^@@/ { split($3, a, ","); n = substr(a[1], 2) + 0; next }
      /^\+/ { print f "\t" n++ "\t" substr($0, 2) }' > "$work/added" || exit 2
      cut -f3- "$work/added" | grep -nE -e "$pattern" > "$work/at"; [ $? -le 1 ] || exit 2
      awk -F'\t' 'FNR == NR { sub(/:.*/, ""); want[$0]; next } FNR in want { f = $1; n = $2; sub(/^[^\t]*\t[^\t]*\t/, ""); print f ":" n ":" $0 }' "$work/at" "$work/added"); rc=$?
  else hits=$(git grep -InE -e "$pattern" -- "${spec[@]}" "${own[@]}"); rc=$?; fi
  [ $rc -le 1 ] || { echo "cannot check: $name: the pattern was refused" >&2; exit 2; }
  hits=$(grep -vE "$allow: *[^ ]" <<<"$hits" | grep .) || continue
  printf '%s\n' "$hits" | cut -c1-200; echo "  ^ $name [$tag]: $message"; status=1
done < <(tr -d '\r' < "$list")
[ $rows -gt 0 ] || { echo "cannot check: patterns.tsv is empty" >&2; exit 2; }
exit $status
