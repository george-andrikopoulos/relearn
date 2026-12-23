#!/usr/bin/env bash
set -o pipefail
make all | tee log || exit
out=$(git log) || exit
if grep -q fix <<<"$out"; then echo yes; fi
