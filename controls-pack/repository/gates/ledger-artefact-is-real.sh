#!/usr/bin/env bash
# [R:features-ledger-names-its-artefact], [R:guarantee-needs-a-reader]: every `Enforced by:` row names, in
# backticks, a file that is tracked (`path`, `path::name` with the name in it) or a test that the code defines;
# the test is not switched off; and a row without one says NOTHING YET.
# Usage: ledger-artefact-is-real.sh [LEDGER]      (default: FEATURES.md)
# 0 clean / 1 a finding / 2 could not check. It does not know whether the artefact could see the failure.
set -u
ledger=${1:-FEATURES.md}
git ls-files --error-unmatch -- "$ledger" >/dev/null 2>&1 || { echo "cannot check: $ledger is not tracked" >&2; exit 2; }
off='#\[ignore|@(Disabled|Ignore)\b|@pytest\.mark\.(skip|xfail)|\b(it|test|describe)\.skip\(|\bt\.Skip\('
def='(fn|def|func|function|class|struct|enum|trait|type|const|interface|mod) +'
status=0 rows=0
say() { echo "$ledger:$1: $2"; status=1; }
while IFS=: read -r line row; do
  rows=$((rows + 1))
  [[ $row == *"NOTHING YET"* ]] && continue
  names=$(grep -oE '`[^`]+`' <<<"$row" | tr -d '`')
  [ -n "$names" ] || { say "$line" "claims a guarantee and names nothing in backticks"; continue; }
  while IFS= read -r t; do
    path=${t%%::*}; name=${t##*::}; name=${name%%(*}
    if [[ $path =~ ^[A-Za-z0-9_./-]+\.[a-z]{1,5}$ ]]; then
      [ -n "$(git ls-files -- "$path" "*/$path")" ] || { say "$line" "\`$path\` is not a tracked file"; continue; }
      [ "$path" = "$t" ] && continue
      where=(-- "$path" "*/$path")
    elif [[ $name =~ ^[a-z][a-z0-9]*(_[a-z0-9]+){2,}$ ]]; then where=(-- . ':!*.md') # it reads like a test
    else continue; fi
    at=$(git grep -nE "($def$name\b|(it|test)\(.$name.)" "${where[@]}" | head -1)
    [ -n "$at" ] || { say "$line" "nothing defines \`$name\`"; continue; }
    file=${at%%:*}; n=${at#*:}; n=${n%%:*}
    # Its own attributes stand directly above it, and a skip call directly below.
    awk -v n="$n" 'NR < n { if (/^[ \t]*[@#\/]/) up = up "\n" $0; else up = "" } NR == n { print up; print } NR == n + 1 { print; exit }' "$file" |
      grep -E "$off" >/dev/null && say "$line" "\`$name\` is there and switched off"
  done <<<"$names"
done < <(git show ":$ledger" | tr -d '\r' | grep -nE '(\*\*|\| *)Enforced by:?')
[ $rows -gt 0 ] || { echo "cannot check: $ledger has no 'Enforced by' row" >&2; exit 2; }
exit $status
