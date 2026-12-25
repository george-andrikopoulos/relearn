#!/usr/bin/env bash
# Turns a command into a question, before it runs, for the rows of ask-before.tsv. Register for
# Bash|PowerShell|Agent|Task under PreToolUse. `ask` shows the reason to the person; `deny` tells the model.
# A row with `once` asks one time in a session. A word in a quoted text does not count, unless the row starts with `any:`.
set -uo pipefail
fail() { echo "[ask-before] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
list=$(dirname "$0")/ask-before.tsv; [ -r "$list" ] || fail "ask-before.tsv is not beside it"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
tool=$(get .tool_name)
case $tool in Bash | PowerShell) text=$(get .tool_input.command) ;; Agent | Task) text="agent $(get .tool_input.model)" ;; *) exit 0 ;; esac
start='(^|[;&|(]|&&|\|\|)[[:space:]]*(sudo |[A-Z_]+=[^ ]* )*'
while IFS=$'\t' read -r name tag tools decision how pattern unless message; do
  case $name in '' | '#'*) continue ;; esac
  [[ " $tools " == *" $tool "* ]] || continue
  if [[ $pattern == any:* ]]; then p=${pattern#any:}; else p="$start($pattern)"; fi
  hit=$(grep -iE -e "$p" <<<"$text"); [ $? -le 1 ] || fail "$name: grep refused the pattern"
  [ -n "$hit" ] || continue
  [ "$unless" = - ] || ! grep -qiE -e "$unless" <<<"$hit" || continue
  if [ "$how" = once ]; then
    seen=${TMPDIR:-/tmp}/ask-before; mkdir -p "$seen"; seen=$seen/$(get .session_id | tr -cd 'A-Za-z0-9_-').$name
    [ ! -e "$seen" ] || continue; : > "$seen"
  fi
  jq -n --arg d "$decision" --arg r "[$tag] $message" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:$d,permissionDecisionReason:$r}}'
  exit 0
done < <(tr -d '\r' < "$list")
exit 0
