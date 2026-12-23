#!/usr/bin/env bash
# test: empty-folder.sh @
for f in ./tests/*.sh; do
    [ -e "$f" ] || continue
    bash "$f" || exit 1
done
echo "all passed"
