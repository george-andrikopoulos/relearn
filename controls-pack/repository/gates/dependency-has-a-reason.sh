#!/usr/bin/env bash
# [R:price-every-dependency]: a dependency that this change adds is named, in backticks, on a line of the
# decisions log, with a reason beside it.
# Usage: dependency-has-a-reason.sh BASE [LOG ...]   (default: ARCHITECTURE.md DECISIONS.md docs/adr docs/decisions)
# Reads Cargo.toml, package.json, go.mod (without `// indirect`), requirements*.txt and pyproject.toml.
# 0 clean / 1 a finding / 2 could not check
set -u
[ $# -ge 1 ] && git rev-parse -q --verify "$1^{commit}" >/dev/null || { echo "usage: $0 BASE [LOG ...]" >&2; exit 2; }
base=$1; shift; [ $# -gt 0 ] || set -- ARCHITECTURE.md DECISIONS.md docs/adr docs/decisions
names() { # REV PATH: one dependency name a line
  git show "$1:$2" 2>/dev/null | tr -d '\r' | awk -v f="$2" '
    f ~ /Cargo\.toml$/ {
      if (/^\[/) { on = /dependencies\]$/
        if (match($0, /dependencies\.[A-Za-z0-9_-]+\]$/)) { s = substr($0, RSTART + 13); sub(/\]$/, "", s); print s }
        next }
      if (/workspace *= *true|path *= *"/) next # listed at the root, or our own
      if (on && match($0, /^"?[A-Za-z0-9_-]+/)) { s = substr($0, RSTART, RLENGTH); sub(/^"/, "", s); print s }
      next }
    f ~ /package\.json$/ {
      if (/"(d|devD|peerD|optionalD)ependencies"[ \t]*:/) { on = 1; sub(/^.*ependencies"[ \t]*:/, "") }
      if (on) { s = $0
        while (match(s, /"[@A-Za-z0-9_.\/-]+"[ \t]*:/)) { t = substr(s, RSTART + 1, RLENGTH - 1); sub(/"[ \t]*:$/, "", t); print t; s = substr(s, RSTART + RLENGTH) }
        if (/}/) on = 0 }
      next }
    f ~ /go\.mod$/ {
      if (/^require \(/) { on = 1; next }
      if (/^\)/) on = 0
      if (/\/\/ indirect/) next
      if (on && NF) print $1; else if (/^require [^(]/) print $2
      next }
    f ~ /pyproject\.toml$/ {
      if (/^\[/) table = ($0 ~ /^\[(dependency-groups|project\.optional-dependencies)\]/)
      if (/^dependencies *= *\[/ || (table && /= *\[/)) on = 1
      if (on) { s = $0; sub(/^[^\[]*= *\[/, "", s)
        while (match(s, /["\047][A-Za-z0-9_.-]+[^"\047]*["\047]/)) { t = substr(s, RSTART + 1, RLENGTH - 2); s = substr(s, RSTART + RLENGTH); sub(/[^A-Za-z0-9_.-].*$/, "", t); print t }
        if (/\][ \t]*$/) on = 0 }
      next }
    { sub(/#.*/, ""); if (match($0, /^[A-Za-z0-9_.-]+/)) print substr($0, 1, RLENGTH) }' | sort -u
}
status=0
for m in $(git diff --name-only --diff-filter=AM "$base" HEAD -- '*Cargo.toml' '*package.json' '*go.mod' '*requirements*.txt' '*pyproject.toml'); do
  for n in $(comm -13 <(names "$base" "$m") <(names HEAD "$m")); do
    line=$(git grep -hF -e "\`$n\`" HEAD -- "$@" 2>/dev/null | awk '{ if (NF > most) { most = NF; best = $0 } } END { print best }')
    if [ -z "$line" ]; then echo "$m: adds $n, and no decision names it"; status=1
    elif [ "$(wc -w <<<"$line")" -lt 8 ]; then echo "$m: adds $n, and its decision gives no reason"; status=1; fi
  done
done
exit $status
