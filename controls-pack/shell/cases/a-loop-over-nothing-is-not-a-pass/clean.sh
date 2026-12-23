#!/usr/bin/env bash
# test: empty-folder.sh @
checked=0
for f in ./tests/*.sh; do
    [ -e "$f" ] || continue
    bash "$f" || exit 1
    checked=$((checked + 1))
done
[ "$checked" -gt 0 ] || { echo "nothing was checked" >&2; exit 2; }
