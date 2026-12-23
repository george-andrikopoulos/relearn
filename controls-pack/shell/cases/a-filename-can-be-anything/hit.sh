#!/usr/bin/env bash
# expect: SC2045 SC2044 sg:names-by-the-line
for f in $(ls); do echo "$f"; done
for f in $(find . -name '*.log'); do echo "$f"; done
git ls-files | while IFS= read -r f; do wc -l "$f"; done
rm "$1"
