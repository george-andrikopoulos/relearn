#!/usr/bin/env bash
# [R:report-the-hit-not-the-match]: a file that holds a secret is not printed, also when nobody listed it.
# Register for Read|Bash|PowerShell under PreToolUse. It reads the configuration, log or data file first, and
# refuses (exit 2) with line numbers and lengths. NUL bytes are dropped, so UTF-16 text is read too.
#   secret-file-is-not-printed.sh --scan FILE...     the same scan by hand: 0 none / 1 some
# It does not see: a secret whose name says nothing, a program's own output, a path from a variable.
set -uo pipefail
name='(token|secret|passw(or)?d|passphrase|api[_-]?key|access[_-]?key|private[_-]?key|authorization|bearer)'
kind='\.(env|xml|ini|toml|ya?ml|json|conf|config|cfg|log|properties|txt|out|pem|key)(\.[A-Za-z0-9]+)?$|(^|/)\.?(env|netrc|npmrc|pypirc|credentials|token)$'
scan() { # prints "line N: L characters" and never the value
  head -c 2000000 -- "$1" | tr -d '\000\r' | awk -v name="$name" '
    /-----BEGIN [A-Z ]*PRIVATE KEY-----/ { print "line " NR ": a private key"; next }
    /^[ \t-]*uses:/ { next } # a pinned action
    { $0 = substr($0, 1, 20000); gsub(/[$][{][^}]*[}]/, ""); low = tolower($0); at = 1 # a longer line is read this far
      while (match(substr(low, at), "(" name "[a-z_-]*[^a-z0-9]?[^a-z0-9]?[^a-z0-9]?[^a-z0-9]?(value[^a-z0-9][^a-z0-9]?[^a-z0-9]?)?(bearer )?|login=)")) {
        at += RSTART + RLENGTH - 1; v = substr($0, at)
        if (substr($0, 1, at - 1) ~ /[${][^A-Za-z0-9]*$/) continue # a reference, and not a value
        if (match(v, /^[A-Za-z0-9_+\/=.~-]+/)) { if (substr(v, RLENGTH + 1, 1) == "(") continue; v = substr(v, 1, RLENGTH)
          # A value has 16 characters or more, letters and digits, and is no path, version, date or name.
          if (length(v) >= 16 && v ~ /[0-9]/ && v ~ /[A-Za-z]/ && v !~ /[\/.].*[\/.]/ && v !~ /^[A-Z][A-Z0-9_]*$/ && v !~ /^[A-Za-z]+([_-][A-Za-z]+)*[_-]?[0-9]?[0-9]?$/) { print "line " NR ": " length(v) " characters"; break } } } }'
}
if [ "${1:-}" = --scan ]; then
  shift; rc=0; for f in "$@"; do o=$(scan "$f"); [ -z "$o" ] || { sed "s|^|$f: |" <<<"$o"; rc=1; }; done; exit $rc
fi
fail() { echo "[secret-file-is-not-printed] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
dir=$(get .cwd); [ -z "$dir" ] || cd "$dir" 2>/dev/null
files=()
case $(get .tool_name) in
Read) files+=("$(get .tool_input.file_path)") ;;
Bash | PowerShell)
  while IFS= read -r part; do
    [[ $part =~ ^[[:space:]]*(cat|head|tail|less|more|bat|type|gc|Get-Content|Select-String|sed|awk|grep|rg|jq|xmllint|strings)[[:space:]] ]] || continue
    [[ $part =~ ^[[:space:]]*(grep|rg)[[:space:]]+(.*[[:space:]])?-[A-Za-z]*[clqL] || $part =~ ^[[:space:]]*sed.*[[:space:]]-i ]] && continue
    read -ra w <<<"$part"; for t in "${w[@]:1}"; do t=${t//[\"\']/}; files+=("${t//\\//}"); done
  done < <(get .tool_input.command | sed -E 's/(&&|\|\||;|\|)/\n/g') ;;
*) exit 0 ;;
esac
for f in "${files[@]}"; do
  [ -f "$f" ] && grep -qiE "$kind" <<<"${f//\\//}" || continue
  found=$(scan "$f" | head -20); [ -n "$found" ] || continue
  { echo "[R:report-the-hit-not-the-match] refused: this file holds what looks like a secret, and the output would be a copy of it."
    echo "$f:"; echo "$found"; echo "Print only the keys, a count, or the lines you name one by one without these."; } >&2
  exit 2
done
exit 0
