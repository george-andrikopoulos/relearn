#!/usr/bin/env bash
# [R:claude-md-recreates-the-project]: the project charter (CLAUDE.md, AGENTS.md) holds what a rebuild needs:
#   1. commands to build, run or test, in a code block     2. what must never break, under a heading that says so
#   3. its design decisions, under a heading that says so, or a link to the file that has them
#   4. a reason beside each decision in the charter         5. a link to another standing document
# Usage: charter-has-its-parts.sh [CHARTER]      (default: CLAUDE.md, or AGENTS.md)
# 0 clean / 1 a finding / 2 could not check. A decision with no reason is accepted with: <!-- why: unknown since DATE -->
# It sees that a reason is there, and not whether it is the reason, or which decision nobody wrote down.
set -u
doc=${1:-}; [ -n "$doc" ] || for d in CLAUDE.md AGENTS.md; do [ -f $d ] && { doc=$d; break; }; done
[ -n "$doc" ] && [ -r "$doc" ] || { echo "cannot check: no charter here" >&2; exit 2; }
# A charter that only imports another one: read that one.
only=$(grep -v '^[[:space:]]*$' "$doc" | tr -d '\r'); [[ $only =~ ^@?([A-Za-z0-9_./-]+\.md)$ ]] && [ -r "$(dirname "$doc")/${BASH_REMATCH[1]}" ] && doc=$(dirname "$doc")/${BASH_REMATCH[1]}
awk -v doc="$doc" '
  function close_item() {
    if (item != "" && !(tolower(item) ~ /because|why|so that|so a |so the |so it |so no|since |reason|otherwise|rather than|instead of|would |to avoid|to keep|to prevent|cannot|must not|, not |never|\[r:|\(see /))
      { print doc ":" at ": a decision with no reason: " substr(item, 1, 70); bad = 1 }
    item = "" }
  { sub(/\r$/, "") }
  /^[ \t]*```/ { fence = !fence; if (fence) { close_item() } next }
  fence { if ($0 ~ /(build|test|run|start|install|lint|check|make|dev|up)/) commands = 1; next }
  /^#+ / { close_item(); match($0, /^#+/); level = RLENGTH; h = tolower($0)
    if (decisions && level <= dlevel) decisions = 0
    if (h ~ /decision|rationale|why /) { decisions = has_decisions = 1; dlevel = level }
    if (h ~ /invariant|never|must (not|hold)|guarantee|constraint|do not|don.t|critical|gotcha|pitfall|safety/) invariants = 1; next }
  /`(npm|pnpm|yarn|bun|cargo|go|make|just|uv|poetry|pytest|mvn|\.\/gradlew|gradle|dotnet|bash|\.\/)[^`]*(build|test|run|start|check|lint|dev|up)[^`]*`/ { commands = 1 }
  /\]\([^)]*\.md[^)]*\)|`[^` ]*\.md`|@[A-Za-z0-9_.\/-]+\.md/ { pointer = 1
    if (tolower($0) ~ /decision|architecture|adr/) has_decisions = 1 }
  decisions && /^([-*]|[0-9]+[.)]) / { close_item(); item = $0; at = NR; next }
  decisions && item != "" { if ($0 ~ /^[ \t]*$/) blank = 1; else if ($0 ~ /^[ \t]/ || !blank) { item = item " " $0; blank = 0 } else close_item() }
  END { close_item()
    if (!commands)      { print doc ": no command to build, run or test it"; bad = 1 }
    if (!invariants)    { print doc ": nothing says what must never break"; bad = 1 }
    if (!has_decisions) { print doc ": no design decisions, and no link to where they are"; bad = 1 }
    if (!pointer)       { print doc ": no link to another standing document"; bad = 1 }
    exit bad }' "$doc"
