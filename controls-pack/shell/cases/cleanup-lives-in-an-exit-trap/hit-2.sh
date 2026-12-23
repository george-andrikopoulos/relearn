#!/usr/bin/env bash
# expect: SC2064 sg:second-exit-trap
a=$(mktemp) || exit
trap "rm -f -- $a" EXIT
b=$(mktemp) || exit
trap 'rm -f -- "$b"' EXIT
