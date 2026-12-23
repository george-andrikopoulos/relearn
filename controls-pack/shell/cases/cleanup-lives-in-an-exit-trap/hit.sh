#!/usr/bin/env bash
# expect: sg:mktemp-without-trap
# test: leaves-nothing-behind.sh @ sort
t=$(mktemp) || exit
sort f >"$t" || exit
rm -f -- "$t"
