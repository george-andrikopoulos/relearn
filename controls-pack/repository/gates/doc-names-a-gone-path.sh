#!/usr/bin/env bash
# [R:doc-currency]: a document names, in backticks, a file that this repository had and has no longer.
# Usage: doc-names-a-gone-path.sh [REPO] [DOC ...]   (default: . README.md CLAUDE.md ARCHITECTURE.md)
# 0 clean / 1 a name is stale / 2 could not check. A path that never existed here is not reported: it
# may belong to another repository, or be an example. Mark history on its line with `was:`.
set -u
repo=${1:-.}; [ $# -gt 0 ] && shift
[ $# -gt 0 ] || set -- README.md CLAUDE.md ARCHITECTURE.md
cd "$repo" || exit 2
if [ "$(git rev-parse --is-shallow-repository 2>/dev/null)" != false ]; then
  echo "cannot check: not a git repository with its full history" >&2; exit 2
fi
tmp=$(mktemp -d) || exit 2
trap 'rm -rf "$tmp"' EXIT
git ls-files > "$tmp/have" && git log --no-renames --diff-filter=D --format= --name-only > "$tmp/gone" || exit 2
docs=(); for d in "$@"; do git ls-files --error-unmatch -- "$d" >/dev/null 2>&1 && docs+=("$d"); done
[ ${#docs[@]} -gt 0 ] || { echo "cannot check: none of the documents is tracked" >&2; exit 2; }
status=0
for d in "${docs[@]}"; do
  git show ":$d" > "$tmp/doc" || exit 2
  awk -v doc="$d" '
    function each_tail(p, set,   i) { set[p] = 1; while ((i = index(p, "/")) > 0) { p = substr(p, i + 1); set[p] = 1 } }
    FILENAME ~ /have$/ { each_tail($0, have); next }
    FILENAME ~ /gone$/ { each_tail($0, gone); next }
    /^[ \t]*(```|~~~)/ { fence = !fence; next }
    fence || /was:/ { next }
    { s = $0
      while (match(s, /`[^`]+`/)) {
        t = substr(s, RSTART + 1, RLENGTH - 2); s = substr(s, RSTART + RLENGTH)
        if (t ~ /\// && (t in gone) && !(t in have)) { printf "%s:%d: `%s` is gone from this repository\n", doc, FNR, t; bad = 1 } } }
    END { exit bad }' "$tmp/have" "$tmp/gone" "$tmp/doc" || status=1
done
exit $status
