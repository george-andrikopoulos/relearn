#!/usr/bin/env bash
# [R:measure-the-claim-not-a-subset]: a check that lists `dir/*.ext`, while dir has subfolders with more *.ext
# files. The loop measures a subset, and its count or its "all" is read as the whole. A move into a subfolder
# narrows such a check without an edit to it, so this must run on every push.
# Usage: glob-misses-a-subfolder.sh [PATHSPEC ...]
#   default: scripts, hooks and workflows whose name says that they check, count, test or lint something
# 0 clean / 1 a finding / 2 could not check. Accept one on its line, or on the line above it:
#   # top-level-only: why the files below it do not belong
# It does not see a folder whose name is in a variable, or a filter that is not a file name.
set -u
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 2
name='(check|verify|validate|lint|audit|test|count|gate|ci|pre-push|pre-commit)'
if [ $# -gt 0 ]; then files=$(git ls-files -- "$@")
else files=$(git ls-files | grep -E "(^|/)[^/]*$name[^/]*\.(sh|bash|py|js|mjs|ps1)$|^\.github/workflows/|(^|/)\.?(git)?hooks/(pre-push|pre-commit)$|(^|/)([Mm]akefile|justfile)$" | grep -vE "(^|/)\.[a-z]+rc\.|\.config\.[a-z]+$"); fi
[ -n "$files" ] || { echo "cannot check: no script to read" >&2; exit 2; }
status=0
while IFS=$'\t' read -r file line dir ext; do
  base=
  for b in "" "${file%/*}/"; do
    [ "$b" = "$file/" ] && b=
    [ -n "$(git ls-files -- ":(glob)$b$dir/*.$ext" | head -1)" ] && { base=$b; found=1; break; }
    found=0
  done
  [ "$found" = 1 ] || continue
  # The files below it that no other word of the script reaches: a second glob, or a recursive walk.
  missed= n=0
  while IFS= read -r f; do
    sub=${f#"$base$dir/"}; sub=${sub%/*}
    grep -qF -e "$dir/$sub/" -e "$dir/${sub%%/*}/" -e "$dir/**" -e "$dir/*/" -- "$file" && continue
    n=$((n + 1)); [ -n "$missed" ] || missed=$f
  done < <(git ls-files -- ":(glob)$base$dir/*/**/*.$ext")
  [ $n -gt 0 ] || continue
  echo "$file:$line: $dir/*.$ext leaves out $n tracked file(s) below it, such as $missed"; status=1
done < <(
  while IFS= read -r f; do [ -f "$f" ] && awk -v f="$f" '
    { sub(/\r$/, ""); keep = prev; prev = ($0 ~ /top-level-only: *[^ ]/); if (keep || prev) next }
    /^[ \t]*(#|\/\/)/ { next }
    { s = $0
      while (match(s, /[A-Za-z0-9_.][A-Za-z0-9_.\/-]*\/\*\.[a-z][a-z0-9]*/)) {
        g = substr(s, RSTART, RLENGTH); c = RSTART > 1 ? substr(s, RSTART - 1, 1) : " "; s = substr(s, RSTART + RLENGTH)
        if (c ~ /[\/}$*~]/) continue
        i = index(g, "/*."); d = substr(g, 1, i - 1); sub(/^\.\//, "", d); print f "\t" NR "\t" d "\t" substr(g, i + 3) }
      if (match($0, /find [A-Za-z0-9_.][A-Za-z0-9_.\/-]* .*-maxdepth 1 /) && match($0, /-name ["'\'']?\*\.[a-z0-9]+/)) {
        e = substr($0, RSTART, RLENGTH); sub(/.*\*\./, "", e); d = $0; sub(/.*find /, "", d); sub(/ .*/, "", d); sub(/^\.\//, "", d)
        print f "\t" NR "\t" d "\t" e } }' "$f"; done <<<"$files" | sort -u)
exit $status
