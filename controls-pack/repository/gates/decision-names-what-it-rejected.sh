#!/usr/bin/env bash
# [R:decisions-log-records-rejected-alternatives]: a decision that this change adds says what was not chosen.
# In a table: the cell under a heading with Rejected, Alternative or Option is not empty, `-`, `none` or `n/a`.
# In a decision record (one file each): a heading with one of those words, or a sentence that rejects something.
# Usage: decision-names-what-it-rejected.sh BASE [LOG ...]   (default: ARCHITECTURE.md DECISIONS.md docs/adr docs/decisions)
#   BASE `--all` reads every decision there is. 0 clean / 1 a finding / 2 could not check
# It cannot see whether the alternative was a real one.
set -u
[ $# -ge 1 ] || { echo "usage: $0 BASE|--all [LOG ...]" >&2; exit 2; }
base=$1; shift; [ $# -gt 0 ] || set -- ARCHITECTURE.md DECISIONS.md docs/adr docs/decisions
[ "$base" = --all ] || git rev-parse -q --verify "$base^{commit}" >/dev/null || { echo "cannot check: no commit $base" >&2; exit 2; }
files=$(git ls-files -- "$@" | grep '\.md$') || { echo "cannot check: no decisions log is tracked" >&2; exit 2; }
added() {
  if [ "$base" = --all ]; then git show "HEAD:$1"; else git diff -U0 "$base" HEAD -- "$1" | sed -n '/^+++ /d; s/^+//p'; fi | tr -d '\r'
}
status=0
while IFS= read -r f; do
  if [[ $f == */* ]]; then # one record a file
    [[ ${f##*/} =~ ^([Aa][Dd][Rr]-?)?[0-9] ]] || continue
    [ "$base" = --all ] || [ -n "$(git diff --name-only --diff-filter=A "$base" HEAD -- "$f")" ] || continue
    git show "HEAD:$f" | tr -d '\r' | awk '
      { low = tolower($0) }
      /^#/ { on = (low ~ /reject|alternative|option|not chosen/); next }
      on && NF { said = 1 }
      low ~ /(rejected|instead of|rather than|alternatives? )/ { said = 1 }
      END { exit !said }' || { echo "$f: says what was decided, and not what was rejected"; status=1; }
  else # a table
    awk -v f="$f" '
      function cell(row, i,   c) { gsub(/\\\|/, "\001", row); split(row, c, "|"); gsub(/^[ \t]+|[ \t]+$/, "", c[i]); return tolower(c[i]) }
      FNR == NR { new[$0] = 1; next }
      !/^\|/ { col = 0; next }
      /^\|[ :|-]+\|$/ { next }
      !col { col = -2
        if (tolower($0) ~ /\| *decision/) { col = -1; k = split($0, h, "|"); for (i = 1; i <= k; i++) if (tolower(h[i]) ~ /reject|alternative|option/) col = i }
        next }
      col == -2 || !($0 in new) { next }
      { v = col > 0 ? cell($0, col) : (tolower($0) ~ /reject|instead of|rather than/ ? "yes" : "")
        if (v ~ /^(-+|none|n\/a|)\.?$/) { printf "%s:%d: the decision names nothing that was rejected\n", f, FNR; bad = 1 } }
      END { exit bad }' <(added "$f") <(git show "HEAD:$f" | tr -d '\r') || status=1
  fi
done <<<"$files"
exit $status
