#!/usr/bin/env bash
# R:a-loop-over-nothing-is-not-a-pass, R:an-unmatched-glob-is-its-own-text
# Usage: empty-folder.sh SCRIPT [ARGS]. Runs a checking script in a folder that holds nothing.
# 0: it refused, and made nothing. 1: it said all was well, or left a file. 2: could not check.
set -uo pipefail                       # no set -e: the status below is read
script=$(realpath -- "${1:?script}") || exit 2; shift
[ -f "$script" ] || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
( cd "$work" && bash "$script" "$@" ) </dev/null >/dev/null 2>&1; rc=$?
left=$(find "$work" -mindepth 1 -print -quit) || exit 2
if [ "$rc" -eq 0 ]; then echo "nothing was there, and it exited 0"; exit 1; fi
if [ "$rc" -eq 126 ] || [ "$rc" -eq 127 ]; then echo "it could not run ($rc)" >&2; exit 2; fi
if [ -n "$left" ]; then echo "it left a file named after the pattern"; exit 1; fi
echo "refused ($rc)"
