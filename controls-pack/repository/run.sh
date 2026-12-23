#!/usr/bin/env bash
# Runs every case of this folder. 0 all as named / 1 a disagreement / 2 a tool is missing.
# A case is a script that builds a small repository in an empty folder. Its header says what to run then:
#   # run: COMMAND      with $GATES, $HOOKS, $PACK set; one line
#   # exit: N           for a hit: the exit code, 1 when not given
#   # says: TEXT        for a hit: a text that the output must hold, so that it is refused for the right reason
# A clean case must exit 0 and print nothing. Give names to run only those: run.sh case-collision
set -u
cd "$(dirname "$0")" || exit 2
PACK=$PWD GATES=$PWD/gates HOOKS=$PWD/hooks; export PACK GATES HOOKS
for t in git jq awk perl vale ast-grep gitleaks; do command -v $t >/dev/null || { echo "UNCHECKED: $t is missing"; exit 2; }; done
root=$(mktemp -d) || exit 2; trap 'rm -rf "$root"' EXIT
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid TMPDIR=$root/tmp
mkdir -p "$TMPDIR"
commit() { git add -A && git commit -q --allow-empty -m "$1"; }
export -f commit
field() { sed -n "s|^# $1: *||p" "$2" | head -1; }
n=0 fails=0
bad() { echo "FAIL $1"; sed 's/^/     /' "$root/out"; fails=$((fails + 1)); }
for c in cases/*/*.sh; do
  tag=${c#cases/}; tag=${tag%%/*}; [ $# -eq 0 ] || [[ " $* " == *" $tag "* ]] || continue
  n=$((n + 1)); here=$root/$n/repo; mkdir -p "$here"; run=$(field run "$c"); says=$(field says "$c"); code=$(field exit "$c")
  ( cd "$here" && git init -q -b main && bash -eu "$PACK/$c" ) > "$root/out" 2>&1 || { bad "$c: the case did not build"; continue; }
  ( cd "$here" && bash -c "$run" ) > "$root/out" 2>&1; rc=$?
  case ${c##*/} in
  hit*) if [ -z "$says" ]; then bad "$c names no reason"
    elif [ $rc = "${code:-1}" ] && grep -qF -e "$says" "$root/out"; then echo "ok   $tag/${c##*/}: $says"
    else bad "$c: exit $rc, wanted ${code:-1} and '$says'"; fi ;;
  clean*) if [ $rc = 0 ] && [ ! -s "$root/out" ]; then echo "ok   $tag/${c##*/}: silent"; else bad "$c: exit $rc"; fi ;;
  *) bad "$c is neither hit nor clean" ;;
  esac
done
for tag in cases/*/; do for k in $(ls "$tag" | sed -E 's/^(hit|clean)\.//; s/(-[0-9])?\.sh$//' | sort -u); do
  ls "$tag"hit."$k"*.sh "$tag"clean."$k"*.sh >/dev/null 2>&1 || { echo "FAIL $tag$k has not both a hit and a clean case"; fails=$((fails + 1)); }
done; done
echo "$n cases, $fails failed"
[ $n -gt 0 ] && [ $fails -eq 0 ]
