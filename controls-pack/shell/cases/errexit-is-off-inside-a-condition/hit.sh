#!/usr/bin/env bash
# expect: SC2310 SC2311
set -e
build() { make all; make test; }
build || echo failed
out=$(build)
echo "got $out"
