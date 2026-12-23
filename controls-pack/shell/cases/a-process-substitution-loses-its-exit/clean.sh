#!/usr/bin/env bash
out=$(git remote) || exit
while read -r t; do echo "at $t"; done <<<"$out"
