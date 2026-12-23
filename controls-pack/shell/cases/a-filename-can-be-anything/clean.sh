#!/usr/bin/env bash
for f in ./*; do
    [ -e "$f" ] || continue
    rm -- "$f"
done
find . -name '*.log' -exec rm -- {} +
git ls-files -z >list || exit
while IFS= read -r -d '' f; do wc -l "./$f"; done <list
