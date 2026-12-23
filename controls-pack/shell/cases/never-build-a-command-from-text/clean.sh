#!/usr/bin/env bash
f=$1
bash -c 'process "$1"' _ "$f"
find . -exec sh -c 'process "$1"' _ {} ';'
ssh -n host 'process -' <"$f"
