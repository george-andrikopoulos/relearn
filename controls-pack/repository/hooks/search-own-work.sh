#!/usr/bin/env bash
# [R:search-before-you-build]: when a command starts a new project, look for the same words in the names and
# the README titles of the projects that are already here, and ask before a second one is made.
# Register for Bash|PowerShell under PreToolUse. OWN_WORK holds the folders to search, one a line; the
# default is the folder above the working folder. It does not see a new component inside a project.
set -uo pipefail
fail() { echo "[search-own-work] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
case $(get .tool_name) in Bash | PowerShell) ;; *) exit 0 ;; esac
part=$(get .tool_input.command | sed -E 's/(&&|\|\||;|\|)/\n/g' | grep -m1 -E '^[[:space:]]*(cargo (new|init)|npm (init|create)|uv init|poetry new|go mod init|gh repo create|dotnet new)( |$)') || exit 0
dir=$(get .cwd); [ -z "$dir" ] || cd "$dir" 2>/dev/null || exit 0
new=
read -ra w <<<"$part"; for t in "${w[@]:2}"; do [[ $t == -* || $t =~ ^(init|create)$ ]] || new=$t; done
[ -n "$new" ] && [ "$new" != . ] || new=$PWD
new=${new%/}; new=${new##*/}
words=$(tr '[:upper:]_.-' '[:lower:]\n\n\n' <<<"$new" | awk 'length($0) >= 4 && !/^(rust|test|demo|tool|tools|server|client|service|project|example|library|core|main|code)$/' | sort -u | paste -sd'|' -)
[ -n "$words" ] || exit 0
found=
while IFS= read -r root; do
  for d in "$root"/*/; do
    d=${d%/}; [ "${d##*/}" = "$new" ] && [ -z "$(ls -A "$d" 2>/dev/null)" ] && continue
    [ "$d" -ef "$PWD" ] && [ "$new" = "${PWD##*/}" ] && continue
    grep -qiE -e "$words" <<<"${d##*/} $(head -5 "$d/README.md" 2>/dev/null)" && found+="  $d"$'\n'
  done
done <<<"${OWN_WORK:-$(dirname "$PWD")}"
[ -n "$found" ] || exit 0
jq -n --arg r "[R:search-before-you-build] before a new \"$new\": these projects of yours have the same words in their name or title.
$(head -6 <<<"$found")" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"ask",permissionDecisionReason:$r}}'
exit 0
