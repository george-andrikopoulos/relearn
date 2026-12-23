#!/usr/bin/env bash
# expect: SC2164 sg:cd-unchecked
if [ -n "$1" ]; then
    cd "$1"
fi
