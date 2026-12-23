#!/usr/bin/env bash
# [R:measure-the-claim-not-a-subset], [R:doc-currency]: a count in a document names the script that counts,
# and the script still gives that number. The scope of the figure is then the script's.
#   It has 30 PDF tests <!-- counted: scripts/count-pdf-tests.sh -->
# The marker belongs to the number before it. The script is tracked, runs from the root, prints one number.
# Usage: figure-has-a-command.sh [DOC ...]      (default: README.md CLAUDE.md)
# 0 clean / 1 a count with no script, or another number / 2 could not check
set -u
[ $# -gt 0 ] || set -- README.md CLAUDE.md
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
status=0 seen=0
for doc in "$@"; do
  [ -f "$doc" ] || continue
  seen=1
  while IFS=$'\t' read -r line kind figure script; do
    if [ "$kind" = bare ]; then echo "$doc:$line: \"$figure\" was typed by hand: name the script that counts it"; status=1; continue; fi
    git ls-files --error-unmatch -- "$script" >/dev/null 2>&1 || { echo "$doc:$line: $script is not a tracked file"; status=1; continue; }
    if ! now=$(bash "$script" 2>/dev/null </dev/null) || ! [[ $now =~ ^[0-9]+$ ]]; then
      echo "$doc:$line: cannot check: $script did not print one number" >&2; exit 2
    fi
    [ "$now" = "$figure" ] || { echo "$doc:$line: says $figure, and $script counts $now"; status=1; }
  done < <(awk '
    { sub(/\r$/, ""); s = $0; marked = 0
      while (match(s, /counted: [A-Za-z0-9_.\/-]+/)) {
        script = substr(s, RSTART + 9, RLENGTH - 9); b = substr(s, 1, RSTART - 1); s = substr(s, RSTART + RLENGTH)
        n = ""; while (match(b, /[0-9][0-9,]*/)) { n = substr(b, RSTART, RLENGTH); b = substr(b, RSTART + RLENGTH) }
        gsub(/,/, "", n); print NR "\tmarked\t" n "\t" script; marked = 1 }
      if (!marked && match(s, /(^|[^A-Za-z0-9_.])[0-9]+(,[0-9][0-9][0-9])*\+? ([A-Za-z-]+ )?(tests|assertions|hooks|gates|checks|detectors|rules|skills)([^A-Za-z-]|$)/)) {
        t = substr(s, RSTART, RLENGTH); gsub(/^[^0-9]+|[^a-z]+$/, "", t); print NR "\tbare\t" t "\t-" } }' "$doc")
done
[ $seen = 1 ] || { echo "cannot check: none of the documents is here" >&2; exit 2; }
exit $status
