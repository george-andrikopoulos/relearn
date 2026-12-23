#!/usr/bin/env bash
# R:cleanup-lives-in-an-exit-trap, R:a-redirect-empties-its-target-first
# Usage: leaves-nothing-behind.sh SCRIPT TOOL... [-- ARGS]
# Runs SCRIPT with each TOOL failing, and again stopped by SIGTERM while TOOL runs, with TMPDIR and the current
# folder in a new place. FIXTURE names a folder to copy there first; its files must be whole afterwards.
# 0: no temporary file is left and no fixture file changed. 1: one is. 2: could not check.
set -uo pipefail                       # no set -e: each status below is read
script=$(realpath -- "${1:?script}") || exit 2; shift
tools=()
while [ $# -gt 0 ] && [ "$1" != -- ]; do tools+=("$1"); shift; done
[ $# -eq 0 ] || shift
[ "${#tools[@]}" -gt 0 ] || { echo "no tool was named" >&2; exit 2; }
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
bad=0
for t in "${tools[@]}"; do
    for how in fails stopped; do
        w=$work/$t.$how; mkdir -p -- "$w/bin" "$w/tmp" "$w/here" || exit 2
        if [ -n "${FIXTURE:-}" ]; then cp -R -- "$FIXTURE/." "$w/here/" || exit 2; fi
        printf '#!/bin/sh\n: >"%s"\nif [ %s = stopped ]; then sleep 1; fi\nexit 1\n' "$w/called" "$how" >"$w/bin/$t" || exit 2
        chmod +x "$w/bin/$t" || exit 2
        ( cd "$w/here" || exit 99; TMPDIR=$w/tmp PATH=$w/bin:$PATH exec bash "$script" "$@" ) >/dev/null 2>&1 &
        pid=$!
        if [ "$how" = stopped ]; then
            for ((i = 0; i < 100; i++)); do if [ -e "$w/called" ]; then break; fi; sleep 0.1; done
            kill -TERM "$pid" 2>/dev/null
        fi
        wait "$pid"
        [ -e "$w/called" ] || { echo "$t: never called" >&2; exit 2; }
        left=$(find "$w/tmp" -mindepth 1 -print -quit) || exit 2
        if [ -n "$left" ]; then echo "$t $how: a temporary file is left"; bad=1; fi
        if [ -n "${FIXTURE:-}" ] && ! diff -r -- "$FIXTURE" "$w/here" >/dev/null; then
            echo "$t $how: a real file is changed or half written"; bad=1; fi
    done
done
[ "$bad" -eq 0 ] && echo "nothing left behind"
exit "$bad"
