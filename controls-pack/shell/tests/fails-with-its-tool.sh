#!/usr/bin/env bash
# Usage: fails-with-its-tool.sh SCRIPT TOOL... [-- ARGS]
# Runs SCRIPT once as it is, then once for each TOOL with that tool replaced by one that prints
# nothing and exits 1. A script that still exits 0 has lost a status on the way.
# 0: every failure was noticed. 1: one was not. 2: could not check.
set -uo pipefail                       # no set -e: each status below is read
script=${1:?script}; shift
tools=()
while [ $# -gt 0 ] && [ "$1" != -- ]; do tools+=("$1"); shift; done
[ $# -eq 0 ] || shift
[ "${#tools[@]}" -gt 0 ] || { echo "no tool was named" >&2; exit 2; }
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
if ! bash "$script" "$@" >"$work/out" 2>&1; then
    echo "the script fails before anything was broken" >&2; exit 2
fi
bad=0
for t in "${tools[@]}"; do
    mkdir "$work/$t.d" || exit 2
    printf '#!/bin/sh\n: >"%s"\nexit 1\n' "$work/$t.called" >"$work/$t.d/$t" || exit 2
    chmod +x "$work/$t.d/$t" || exit 2
    PATH="$work/$t.d:$PATH" bash "$script" "$@" >"$work/out" 2>&1; rc=$?
    if [ ! -e "$work/$t.called" ]; then echo "$t: never called" >&2; exit 2
    elif [ "$rc" -eq 0 ]; then echo "$t: failed, and the script exited 0"; bad=1
    else echo "$t: noticed ($rc)"; fi
done
exit "$bad"
