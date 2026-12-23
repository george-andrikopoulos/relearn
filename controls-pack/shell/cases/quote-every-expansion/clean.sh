#!/usr/bin/env bash
f=$1
rm -- "$f"
opts=(--name "my file")
printf '%s\n' "$@" "${opts[@]}"
