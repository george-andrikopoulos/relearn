#!/usr/bin/env bash
# [R:verify-tracked-after-move]: a file that was tracked is gone from its path and lies somewhere git ignores.
# Usage: moved-file-is-tracked.sh [BASE]    looks at BASE..HEAD (when given), the index and the working tree
# 0 clean / 1 a finding / 2 could not check. Run it where the file was moved: a clone does not have it.
set -u
old=${1:-HEAD}
git rev-parse -q --verify "$old^{commit}" >/dev/null || { echo "cannot check: no commit $old" >&2; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 2
tmp=$(mktemp -d) || exit 2; trap 'rm -rf "$tmp"' EXIT
git diff --name-only --no-renames --diff-filter=D "$old" > "$tmp/gone" || exit 2
[ -s "$tmp/gone" ] || exit 0
awk -F/ '{ print $NF }' "$tmp/gone" | sort -u > "$tmp/names"
git ls-files -oi --exclude-standard | awk -F/ 'FNR == NR { want[$0]; next } $NF in want' "$tmp/names" - > "$tmp/ignored"
status=0
while IFS= read -r g; do
  while IFS= read -r i; do
    [ "${i##*/}" = "${g##*/}" ] || continue
    # The same file, also when somebody edited it since: half of its lines are there.
    git show "$old:$g" | tr -d '\r' |
      awk 'FNR == NR { sub(/\r$/, ""); has[$0]; next } NF { n++; if ($0 in has) same++ } END { exit !(n && same * 2 >= n) }' "$i" - || continue
    echo "$g: now at $i, which git ignores"; status=1
  done < "$tmp/ignored"
done < "$tmp/gone"
exit $status
