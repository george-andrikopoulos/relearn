#!/usr/bin/env bash
failed=0
out=$(cat list) || exit
while read -r f; do
    if [ "$f" = stop ]; then exit 1; fi
    [ -s "$f" ] || failed=1
done <<<"$out"
exit "$failed"
