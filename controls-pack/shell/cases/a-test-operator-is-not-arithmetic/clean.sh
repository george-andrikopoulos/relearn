#!/usr/bin/env bash
set -e
n=0
n=$((n + 1))
if ((n > 9)); then echo big; fi
m=$(date +%m)
echo "$((10#$m + 1))"
