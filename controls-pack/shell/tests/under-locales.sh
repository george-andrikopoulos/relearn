#!/usr/bin/env bash
# R:a-tools-output-depends-on-the-locale
# Usage: under-locales.sh SCRIPT [ARGS]. The output must be the same in English, German and Turkish.
# Set LOCALES to choose others. 0: same. 1: differs. 2: a locale is not installed, or the script fails in C.
set -uo pipefail                       # no set -e: each status below is read
script=${1:?script}; shift
read -r -a names <<<"${LOCALES:-de_DE.UTF-8 tr_TR.UTF-8}"
have=$(locale -a) || exit 2
want=$(LC_ALL=C bash "$script" "$@") || { echo "it fails under C" >&2; exit 2; }
bad=0
for l in "${names[@]}"; do
    if ! grep -qiE -- "^${l%%.*}\.utf-?8$" <<<"$have"; then echo "$l is not installed" >&2; exit 2; fi
    got=$(LC_ALL=$l bash "$script" "$@") || { echo "$l: it failed"; bad=1; continue; }
    if [ "$got" != "$want" ]; then echo "$l: another answer"; bad=1; fi
done
[ "$bad" -eq 0 ] && echo "same in ${#names[@]} locales"
exit "$bad"
