#!/usr/bin/env bash
# [R:doc-currency], [R:claude-md-recreates-the-project]: a command in a code block of a document runs a
# script, a make target, a just recipe or an npm script that this repository does not have.
# Usage: doc-command-exists.sh [DOC ...]      (default: README.md CLAUDE.md CONTRIBUTING.md)
# 0 clean / 1 a finding / 2 could not check. A block that changes folder or fetches something is left alone
# from that line on. It does not run the command.
set -u
[ $# -gt 0 ] || set -- README.md CLAUDE.md CONTRIBUTING.md
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
status=0 seen=0
tracked() { git ls-files --error-unmatch -- "$1" >/dev/null 2>&1; }
for doc in "$@"; do
  tracked "$doc" || continue
  seen=1
  while IFS=$'\t' read -r line kind name; do
    case $kind in
      file) tracked "$name" && continue ;;
      npm) [ -f package.json ] || continue
        awk -v n="\"$name\"" '/"scripts"[ \t]*:/ { on = 1 } on && index($0, n) { found = 1 } on && /}/ { on = 0 } END { exit !found }' package.json && continue ;;
      make) f=$(ls GNUmakefile makefile Makefile 2>/dev/null | head -1); [ -n "$f" ] || continue
        # A makefile that includes others, or has pattern rules, is not read further.
        grep -qE '^-?include |^[^#=]*%[^=]*:([^=]|$)' "$f" && continue
        awk -v n="$name" '/^[A-Za-z0-9_.\/ -]+:([^=]|$)/ { split($0, a, ":"); k = split(a[1], t, " "); for (i = 1; i <= k; i++) if (t[i] == n) f = 1 } END { exit !f }' "$f" && continue ;;
      just) f=$(ls justfile Justfile .justfile 2>/dev/null | head -1); [ -n "$f" ] || continue
        grep -qE "^(import|mod) " "$f" && continue
        grep -qE "^(@?$name( |:)|alias $name )" "$f" && continue ;;
    esac
    echo "$doc:$line: the command needs $kind \`$name\`, and it is not here"; status=1
  done < <(awk '
    function out(kind, name) { if (name ~ /^[A-Za-z0-9_.\/:-]+$/) print NR "\t" kind "\t" name }
    { sub(/\r$/, "") }
    /^[ \t]*(```|~~~)/ { fence = !fence; away = 0; shell = ($0 ~ /(```|~~~)[ \t]*(sh|bash|console|shell|shell-session|zsh)?[ \t]*$/); next }
    !fence || !shell || away { next }
    { s = $0; sub(/^[ \t]*([$>] )?/, "", s); sub(/[ \t]#.*$/, "", s)
      if (s ~ /(^|[ ;&(])(cd|pushd|git clone|docker|podman|ssh|wsl|curl|wget)([ \t]|$)/) { away = 1; next }
      if (s ~ /<<|\\$/) { away = 1 }
      n = split(s, w, /[ \t]+/)
      if (w[1] ~ /^(bash|sh|python3?|node)$/ && w[2] ~ /^(\.\/)?[A-Za-z0-9_-]+(\/[A-Za-z0-9_.-]+)*\.(sh|py|js|mjs|ts)$/) { sub(/^\.\//, "", w[2]); out("file", w[2]) }
      else if (w[1] ~ /^\.\/[A-Za-z0-9_\/-]+\.(sh|py)$/) { sub(/^\.\//, "", w[1]); out("file", w[1]) }
      else if (w[1] ~ /^(npm|pnpm|yarn|bun)$/ && w[2] == "run" && w[3] !~ /^-/) out("npm", w[3])
      else if (w[1] == "make" && n >= 2 && w[2] !~ /[=-]/) out("make", w[2])
      else if (w[1] == "just" && n >= 2 && w[2] !~ /[=-]/) out("just", w[2]) }' "$doc")
done
[ $seen = 1 ] || { echo "cannot check: none of the documents is tracked" >&2; exit 2; }
exit $status
