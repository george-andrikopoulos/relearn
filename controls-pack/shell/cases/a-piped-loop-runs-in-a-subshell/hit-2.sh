#!/usr/bin/env bash
# expect: sg:exit-in-piped-loop
cat list | while read -r f; do
    if [ ! -s "$f" ]; then exit 1; fi
done
echo "all there"
