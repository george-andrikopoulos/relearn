#!/bin/bash
# run-largest.sh SECONDS EXPECTED-EXIT PROGRAM [ARGUMENT...] <INPUT   The verdict's own executable, on the largest input.
#   0 it ended as expected / 1 it did not / 2 could not run          [R:a-verdict-bounds-no-stack-or-time]
[ $# -ge 3 ] && [ -x "$3" ] || { echo "usage: run-largest.sh SECONDS EXPECTED-EXIT PROGRAM [ARGUMENT...]" >&2; exit 2; }
s=$1; want=$2; shift 2; timeout "$s" "$@" >/dev/null; r=$?
[ $r != "$want" ] || exit 0
case $r in 133) w="SIGTRAP: it ran out of stack";; 132) w="SIGILL: it panicked";; 137) w="killed: out of memory";; 124) w="still running after $s s";; *) w="exit $r, not $want";; esac
echo "largest-input: $1: $w"; exit 1
