#!/usr/bin/env bash
# R:a-sourced-file-runs-in-the-callers-shell
# Usage: sourced-leaves-no-trace.sh FILE [FUNCTION-CALL]. Loads FILE in a hostile shell, runs the call there,
# and compares the shell's options, IFS, folder and traps before and after.
# 0: it worked and changed none of them. 1: it broke or changed one. 2: could not check.
set -uo pipefail                       # no set -e: the status below is read
file=$(realpath -- "${1:?file}") || exit 2
[ -f "$file" ] || exit 2
export FILE=$file CALL=${2:-:}
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
cd "$work" || exit 2
# shellcheck disable=SC2016 # the text is a program for the inner bash
bash --norc --noprofile >out 2>err <<'INNER'
shopt -s expand_aliases
alias grep='grep --color=always' ls='ls -F' rm='rm -i' cd='false'
set -euf -o noclobber
IFS=:
state() { set +o; shopt; printf 'IFS=%q\nPWD=%q\n' "$IFS" "$PWD"; trap -p; }
state >before
. "$FILE" </dev/null >/dev/null
eval "$CALL" </dev/null >/dev/null
state >after
INNER
rc=$?
[ -s before ] || { echo "the hostile shell did not start" >&2; exit 2; }
if [ "$rc" -ne 0 ] || [ ! -s after ]; then echo "it broke in a strict shell ($rc): $(head -n 1 err)"; exit 1; fi
if ! diff before after; then echo "it changed the caller's shell"; exit 1; fi
echo "left as it was"
