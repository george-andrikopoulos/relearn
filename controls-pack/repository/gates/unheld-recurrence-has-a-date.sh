#!/usr/bin/env bash
# [R:signal-needs-a-consequence]: a rule that recurred while only prose holds it blocks the push, unless
# somebody accepted it by name until a date. The date passes, and the gate is red again.
# Usage: relearn list --format tsv | unheld-recurrence-has-a-date.sh ACCEPTED TODAY
#   ACCEPTED: tag <TAB> YYYY-MM-DD (accepted until) <TAB> last recurrence known then <TAB> why
# 0 clean / 1 a finding / 2 could not check
set -u
[ $# -eq 2 ] && [ -r "$1" ] && [[ $2 =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || { echo "usage: $0 ACCEPTED TODAY < rules.tsv" >&2; exit 2; }
awk -F'\t' -v today="$2" '
  { sub(/\r$/, "") }
  FILENAME != "-" { if ($0 !~ /^#/ && NF >= 4 && $4 != "") { until[$1] = $2; known[$1] = $3; used[$1] = 0 }; next }
  /^#/ { if ($5 == "status" && $7 == "recurrences" && $8 == "last_recurrence") header = 1; next }
  !header { exit 2 }
  { rows++ }
  $5 == "active" && $7 > 0 {
    if (!($1 in until)) { print $1 ": recurred " $7 " time(s), last " $8 ", held by prose only, accepted by nobody"; bad = 1; next }
    used[$1] = 1
    if (until[$1] < today) { print $1 ": accepted until " until[$1] ", and that has passed"; bad = 1 }
    if ($8 > known[$1])    { print $1 ": recurred again on " $8 " after it was accepted"; bad = 1 } }
  END {
    if (!header || !rows) { print "cannot check: no rule table on stdin"; exit 2 }
    for (t in used) if (!used[t]) { print t ": accepted, and no longer unheld: remove the line"; bad = 1 }
    exit bad }' "$1" -
