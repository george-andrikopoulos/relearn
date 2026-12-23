#!/usr/bin/env bash
# expect: sg:glob-loop-untested
# test: empty-folder.sh @
for f in ./*.log; do
    cat -- "$f" >>all
done
