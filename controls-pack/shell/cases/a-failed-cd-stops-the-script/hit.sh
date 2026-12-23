#!/usr/bin/env bash
# expect: sg:cd-unchecked
set -e
cd "$1"
rm -f -- ./*.tmp
