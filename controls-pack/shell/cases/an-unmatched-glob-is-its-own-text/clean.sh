#!/usr/bin/env bash
# test: empty-folder.sh @
n=0
for f in ./*.log; do
    [ -e "$f" ] || continue
    n=$((n + 1))
done
[ "$n" -gt 0 ]
