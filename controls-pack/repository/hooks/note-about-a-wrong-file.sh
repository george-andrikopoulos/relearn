#!/usr/bin/env bash
# [R:repair-the-lying-artefact]: a note that says another file is stale or wrong, while that file still says it.
# Whoever reads the file, and not the note, is misled again. Register for Write|Edit|MultiEdit under PreToolUse.
# It reads the text that is about to be added to a .md file, a memory included, and refuses it one time per file
# named, unless this session already wrote to that file. Not yours to repair: say `owner:` and who, in the note.
set -uo pipefail
fail() { echo "[note-about-a-wrong-file] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
target=$(get .tool_input.file_path | tr '\\' '/')
case $target in *.md | *.mdx | *.txt | */memory/*) ;; *) exit 0 ;; esac
# A record of the past, and a list of what is still to be done, may say that a file is wrong.
case $target in *CHANGELOG* | *TODO* | */adr/* | */decisions/*) exit 0 ;; esac
added=$(jq -r '[.tool_input.content, .tool_input.new_string, (.tool_input.edits[]?.new_string)] | map(select(. != null)) | join("\n")' <<<"$input" | tr -d '\r')
wrong='(is|are|remains?|still|now) (also |now |still |simply |badly )?(stale|wrong|outdated|out of date|incorrect|false|misleading|a lie|no longer (true|right|correct))'
grep -qE 'owner: *[^ ]' <<<"$added" && exit 0
log=$(get .transcript_path)
# One sentence that names a file and says so. A sentence may go over a line end, and not over an empty line.
while IFS= read -r s; do
  grep -qiE "\b$wrong\b" <<<"$s" || continue
  file=$(sed -E "s/\b$wrong\b.*//I" <<<"$s" | grep -oE '[~A-Za-z0-9_./-]*[A-Za-z0-9_-]+\.(md|sh|py|js|mjs|ts|toml|ya?ml|json|ps1|rs|go|service)\b' | tail -1)
  base=${file##*/}
  [ -n "$file" ] && [ "$base" != "${target##*/}" ] || continue
  # Repaired in this session, before the note: the note is only the record.
  [ -r "$log" ] && jq -e --arg b "$base" 'select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and (.name | test("^(Write|Edit|MultiEdit)$")))
    | .input.file_path // "" | gsub("\\\\"; "/") | select(("/" + .) | endswith("/" + $b))' "$log" >/dev/null 2>&1 && continue
  seen=${TMPDIR:-/tmp}/note-about-a-wrong-file; mkdir -p "$seen"; seen=$seen/$(get .session_id | tr -cd 'A-Za-z0-9_-').$base
  [ ! -e "$seen" ] || continue; : > "$seen"
  jq -n --arg r "[R:repair-the-lying-artefact] this note says that $file is wrong, and $file still says it to everybody who reads it. Repair $file first, then write the note if it still says anything. If it is not yours to repair, write the note with \`owner:\` and who it is, and tell the user." \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
done < <(awk 'BEGIN { RS = "" } { gsub(/\n/, " "); gsub(/\. +/, ".\n"); print }' <<<"$added")
exit 0
