#!/usr/bin/env bash
# R:shell-stays-small-and-checked. The gate: every tracked shell script, found by name or by first line,
# goes through ShellCheck and the ast-grep rules, and one that has outgrown MAX_LINES needs a line that says why.
# Usage: check-shell.sh PACK-FOLDER. 0: clean. 1: a finding. 2: no script, or a tool is missing.
set -uo pipefail                       # no set -e: every finding is reported
pack=$(realpath -- "${1:?folder with .shellcheckrc and sgconfig.yml}") || exit 2
SHELLCHECK=${SHELLCHECK:-shellcheck} AST_GREP=${AST_GREP:-ast-grep}
for t in git "$SHELLCHECK" "$AST_GREP"; do command -v "$t" >/dev/null || { echo "$t is missing" >&2; exit 2; }; done
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
list=$work/list; copy=$work/copy
git ls-files -z >"$list" || exit 2
scripts=()
while IFS= read -r -d '' f; do
    [ -f "$f" ] || continue
    IFS= read -r first <"$f" 2>/dev/null || :
    case $f in *.sh | *.bash | *.bats) scripts+=("./$f"); continue ;; esac
    if [[ ${first:-} =~ ^'#!'.*(ba|da|k|/)sh ]]; then scripts+=("./$f"); fi
done <"$list"
[ "${#scripts[@]}" -gt 0 ] || { echo "no shell script was found" >&2; exit 2; }
bad=0
"$SHELLCHECK" --rcfile "$pack/.shellcheckrc" -f gcc -- "${scripts[@]}" || bad=1
# ast-grep knows a language by the file's name and says nothing about a script with no extension, so each is
# scanned under a name that has one.
for f in "${scripts[@]}"; do
    case $f in *.sh | *.bash | *.bats) to=$copy/$f ;; *) to=$copy/$f.sh ;; esac
    mkdir -p -- "$(dirname -- "$to")" && cp -- "$f" "$to" || exit 2
done
( cd "$copy" && "$AST_GREP" scan -c "$pack/sgconfig.yml" --no-ignore hidden --report-style short . </dev/null ) || bad=1
if [ -f .shellcheckrc ] && grep -q '^shell=' .shellcheckrc; then echo ".shellcheckrc: shell= hides every bashism in sh"; bad=1; fi
for f in "${scripts[@]}"; do
    n=$(grep -cvE '^[[:space:]]*(#|$)' -- "$f") || n=0
    if [ "$n" -gt "${MAX_LINES:-100}" ] && ! grep -q '^# long because: .' -- "$f"; then
        echo "$f: $n lines of code. Rewrite it, or say '# long because: ...'"; bad=1; fi
done
echo "checked ${#scripts[@]} scripts"
exit "$bad"
