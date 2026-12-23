#!/usr/bin/env bash
# [R:signal-needs-a-consequence]: a signal that can stop nothing, and that names nobody who reads it:
#   - a hook of Claude Code that never refuses: no exit 2, no deny, ask or block in its answer
#   - a step of a GitHub workflow, or a GitLab job, that runs a check and goes on when it fails
# Accept one with a line in the script, or in the step:   # reader: who, how often, and what they do then
# A hook that only counts or logs says so in the same way:  # reader: none, it feeds NAME
# Usage: signal-names-its-reader.sh [SETTINGS ...]      (default: every tracked settings*.json, hooks.json)
# 0 clean / 1 a finding / 2 could not check. It does not see the log of another program that nobody opens.
set -u
command -v jq >/dev/null || { echo "cannot check: jq is missing" >&2; exit 2; }
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 2
status=0 seen=0
if [ $# -eq 0 ]; then mapfile -t settings < <(git ls-files -- '*settings*.json' '*hooks.json'); set -- ${settings[@]+"${settings[@]}"}; fi
for s in "$@"; do
  cmds=$(jq -r '.hooks? // empty | .. | .command? // empty' "$s" 2>/dev/null | tr -d '\r' | sort -u) || { echo "cannot check: $s is not JSON" >&2; exit 2; }
  while IFS= read -r c; do
    [ -n "$c" ] || continue
    name=$(grep -oE '[A-Za-z0-9_./-]+\.(sh|bash|py|js|mjs|ts|ps1)' <<<"$c" | tail -1)
    [ -n "$name" ] || continue
    # hooks/relearn/x.sh and hooks/x.sh are two hooks: match the end of the path, the longest first.
    file= t=${name#/}; while [ -z "$file" ]; do file=$(git ls-files -- "$t" "*/$t" | head -1); [[ $t == */* ]] || break; t=${t#*/}; done
    [ -n "$file" ] && [ -f "$file" ] || continue
    seen=1
    grep -qE 'reader: *[^ ]' "$file" && continue
    # Its comments may name what it does not do.
    grep -vE '^[[:space:]]*(#|//)' "$file" | grep -qE '(exit|exit\(|process\.exitCode ?=) ?2\b|["'\''=](deny|ask|block)\b' && continue
    echo "$file: this hook can refuse nothing, and names nobody who reads it"; status=1
  done <<<"$cmds"
done
while IFS= read -r w; do
  [ -f "$w" ] || continue
  seen=1
  awk -v f="$w" '
    function close_step() {
      if (muted && check != "" && !ok) { print f ":" muted ": it goes on when this check fails, and names no reader: " check; bad = 1 }
      muted = 0; check = ""; ok = 0 }
    { sub(/\r$/, "") }
    /^[ \t]*- / { match($0, /^[ \t]*/); if (!open || RLENGTH <= ind) { close_step(); ind = RLENGTH; open = 1 } }
    f !~ /workflows/ && /^[^ \t#-]/ { close_step() }
    /^[ \t]*(- )?steps:/ { open = 0 }
    /reader: *[^ ]/ { ok = 1 }
    /^[ \t]*(- )?(continue-on-error|allow_failure): *true/ { muted = NR; next }
    /^[ \t]*#/ { next }
    match($0, /(cargo (test|clippy|fmt|audit|deny|check)|go (test|vet)|(npm|pnpm|yarn) (run )?(test|audit|lint|check)[a-z:-]*|pytest|ruff check|mypy|eslint|shellcheck|golangci-lint|trivy|semgrep|(verify|check|gate|lint|test)[a-z_-]*\.sh)/) {
      if (check == "") check = substr($0, RSTART, RLENGTH) }
    END { close_step(); exit bad }' "$w" || status=1
done < <(git ls-files -- '.github/workflows/*.yml' '.github/workflows/*.yaml' '.gitlab-ci.yml')
[ $seen = 1 ] || { echo "cannot check: no hook and no workflow here" >&2; exit 2; }
exit $status
