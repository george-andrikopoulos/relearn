#!/usr/bin/env bash
# [R:definition-of-done-every-change], [R:wired-artifact]: an item newly ticked `[x]` names, in backticks,
# something that is there: a tracked path, a commit, or a name that the code defines.
# Usage: closed-item-names-its-artefact.sh BASE [LIST ...]      (default list: TODO.md)
# 0 clean / 1 a finding / 2 could not check
set -u
[ $# -ge 1 ] && git rev-parse -q --verify "$1^{commit}" >/dev/null || { echo "usage: $0 BASE [LIST ...]" >&2; exit 2; }
base=$1; shift; [ $# -gt 0 ] || set -- TODO.md
[ -n "$(git ls-files -- "$@")" ] || { echo "cannot check: no such list is tracked" >&2; exit 2; }
status=0
is_here() {
  local t=${1%%(*} name=${1##*::}; t=${t%%::*}; t=${t#./}; name=${name%%(*}
  if [ -n "$(git ls-files -- "$t" 2>/dev/null)" ]; then
    [[ $1 != *::* ]] && return 0
    git grep -qwF -e "$name" -- "$t" && return 0
  fi
  [[ $1 =~ ^[0-9a-f]{7,40}$ ]] && git cat-file -e "$1^{commit}" 2>/dev/null && return 0
  [[ $name =~ ^[A-Za-z_][A-Za-z0-9_]{3,}$ ]] &&
    git grep -qE "(fn|def|func|function|class|struct|enum|trait|type|const|interface) +$name\b" -- . ':!*.md'
}
while IFS= read -r item; do
  ok=
  while IFS= read -r t; do [ -n "$t" ] && is_here "$t" && { ok=1; break; }; done < <(grep -oE '`[^`]+`' <<<"$item" | tr -d '`')
  [ -n "$ok" ] || { echo "closed, and names nothing that is here: ${item:0:90}"; status=1; }
done < <(git diff -U0 "$base" HEAD -- "$@" | tr -d '\r' | awk '
  function flush() { if (item != "") print item; item = "" }
  /^\+[ \t]*[-*] \[[xX]\] / { flush(); item = $0; sub(/^\+[ \t]*[-*] \[[xX]\] /, "", item); next }
  item != "" && /^\+[ \t]+[^ \t*-]/ { sub(/^\+[ \t]+/, " "); item = item $0; next } # the rest of the same item
  { flush() }
  END { flush() }')
exit $status
