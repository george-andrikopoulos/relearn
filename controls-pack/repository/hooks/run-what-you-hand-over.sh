#!/usr/bin/env bash
# [R:verify-through-production-path], [R:no-silent-spend]: the last message of a turn gives the person a
# command that nobody ran, or a check that the assistant could have made. Register under Stop, no matcher.
# It sends the message back one time. The next message says what the run showed, or that it is untested, and passes.
#   - a line in a ```bash, sh, shell, console, powershell, pwsh, ps1 or cmd block, or a command in a sentence that
#     says run, whose text no Bash or PowerShell call of this session holds, in that shell
#   - "worth a one-line check", "you may want to verify", "double-check that", "not verified: "
# It reads the transcript of this session and keeps nothing. A command with a placeholder, <like-this>, cannot be run.
set -uo pipefail
fail() { echo "[run-what-you-hand-over] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
[ "$(get .stop_hook_active)" != true ] || exit 0 # it was sent back already
log=$(get .transcript_path); [ -r "$log" ] || fail "the transcript cannot be read"
last=$(get .last_assistant_message)
[ -n "$last" ] || last=$(jq -rs '[.[] | select(.type == "assistant") | [.message.content[]? | select(.type == "text") | .text] | join("\n") | select(. != "")] | last // ""' "$log" | tr -d '\r')
[ -n "$last" ] || exit 0
# The person was told: the claim is honest.
grep -qiE '\b(untested|not tested|have not run|haven.t run|did not run|didn.t run|not run (it|them|these|this)|never run|could not run|couldn.t run|cannot run)\b' <<<"$last" && exit 0
squeeze() { tr -s '[:space:]' ' ' | sed 's/^ //; s/ $//'; }
ran() { jq -r --arg t "$1" 'select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and .name == $t) | .input.command // ""' "$log" | squeeze; }
bash_ran=$(ran Bash) ps_ran=$(ran PowerShell)
found=
while IFS=$'\t' read -r shell cmd; do
  cmd=$(sed -E 's/^(\$|>|PS [^>]*>) //; s/ +#.*$//' <<<"$cmd" | squeeze)
  # A comment, a change of folder, a placeholder, a sign-in, an editor: nothing to run, or only the person can.
  [ ${#cmd} -ge 6 ] || continue
  grep -qE '^(#|cd |Set-Location |export |\$env:|[A-Z_]+=[^ ]*$)|<[a-zA-Z][^>]*>|\.\.\.|YOUR[_-]|^(sudo|ssh|passwd) | login( |$)' <<<"$cmd" && continue
  case $shell in powershell | pwsh | ps1) all=$ps_ran ;; cmd) all="$bash_ran $ps_ran" ;; *) all=$bash_ran ;; esac
  [[ $all == *"$cmd"* ]] || found+="  $cmd   ($shell)"$'\n'
done < <(awk '
  /^[ \t]*```/ { if (on) { on = 0 } else { l = tolower($0); gsub(/[` \t]/, "", l); on = l ~ /^(bash|sh|shell|console|powershell|pwsh|ps1|cmd)$/ ? 1 : 2; lang = l }; next }
  on == 1 && NF && (lang != "console" || /^[ \t]*(\$|>|PS )/) { print lang "\t" $0 }' <<<"$last")
left=$(grep -oiE '\b(worth a (quick|one-line|brief) (check|look)|you (may|might) want to (check|verify|confirm)|(please )?double-check that|worth (checking|verifying|confirming))\b[^.]*' <<<"$last" | head -2)
[ -n "$found$left" ] || exit 0
reason="Before you stop:"
[ -z "$found" ] || reason+=$'\n'"[R:verify-through-production-path] you hand over commands that did not run in this session. Run each one as written, in its own shell, against the real files. If you must not or cannot, say that it is untested."$'\n'"$(head -5 <<<"$found")"
[ -z "$left" ] || reason+=$'\n'"[R:no-silent-spend] you leave this check to the person: \"$left\". If it is one command in your remit, make it now and give the result."
jq -n --arg r "$reason" '{decision:"block",reason:$r}'
exit 0
