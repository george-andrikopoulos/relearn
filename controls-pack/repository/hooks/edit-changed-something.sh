#!/usr/bin/env bash
# [R:verdict-survives-the-channel]: `sed -i` and `perl -i` exit 0 when their pattern matches nothing.
# Register this script for Bash under PreToolUse and under PostToolUse. Before the command it notes a hash of
# each file that the edit names; after it, a file with the same hash is reported to the model (exit 2).
# It does not see: a file named by a variable or by xargs, an edit inside a script file, an interpreter's own write.
set -uo pipefail
fail() { echo "[edit-changed-something] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
[ "$(get .tool_name)" = Bash ] || exit 0
# Without CR: the sed of Git Bash writes LF for every CRLF, also when its pattern matches nothing.
hash() { tr -d '\r' < "$1" | git hash-object --stdin; }
cmd=$(get .tool_input.command); id=$(get .tool_use_id | tr -cd 'A-Za-z0-9_-'); [ -n "$id" ] || exit 0
note=${TMPDIR:-/tmp}/edit-changed-something/$id
case $(get .hook_event_name) in
PreToolUse)
  grep -qE '\b(sed|perl)\b.* -[A-Za-z0-9]*i' <<<"$cmd" || exit 0
  dir=$(get .cwd); [ -z "$dir" ] || cd "$dir" 2>/dev/null || exit 0
  mkdir -p "${note%/*}" && : > "$note" || fail "no scratch folder"
  while IFS= read -r part; do
    read -ra w <<<"$part"; [ ${#w[@]} -gt 0 ] || continue
    if [ "${w[0]}" = cd ]; then t=${w[1]:-}; cd "${t//[\"\']/}" 2>/dev/null; continue; fi
    [[ ${w[0]} =~ ^(sed|perl)$ && $part =~ \ -[A-Za-z0-9]*i || $part =~ \ --in-place ]] || continue
    for t in "${w[@]:1}"; do
      t=${t//[\"\']/}; [[ $t == -* ]] && continue
      while IFS= read -r f; do [ -f "$f" ] && printf '%s\t%s\n' "$(hash "$f")" "$(cd "$(dirname "$f")" && pwd)/$(basename "$f")" >> "$note"; done < <(compgen -G "$t")
    done
  done < <(sed -E 's/(&&|\|\||;)/\n/g' <<<"$cmd") ;;
PostToolUse)
  [ -s "$note" ] || { rm -f "$note"; exit 0; }
  same=$(while IFS=$'\t' read -r h f; do [ -f "$f" ] && [ "$(hash "$f")" = "$h" ] && echo "  $f"; done < "$note"); rm -f "$note"
  [ -z "$same" ] && exit 0
  { echo "[R:verdict-survives-the-channel] the edit exited 0 and changed nothing in:"; echo "$same"
    echo "The pattern did not match. Look at the text that is there (CRLF, or another spelling) before you go on. The line endings may have changed."; } >&2
  exit 2 ;;
esac
exit 0
