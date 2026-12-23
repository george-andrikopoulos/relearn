#!/usr/bin/env bash
# fixture: whole
# test: leaves-nothing-behind.sh @ sort
tmp=$(mktemp ./f.XXXXXX) || exit
trap 'rm -f -- "$tmp"' EXIT
sort f >"$tmp" && mv -- "$tmp" f
