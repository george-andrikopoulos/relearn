#!/usr/bin/env bash
# test: leaves-nothing-behind.sh @ sort
t=$(mktemp) || exit
trap 'rm -f -- "$t"' EXIT
sort f >"$t"
