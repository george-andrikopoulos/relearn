#!/usr/bin/env bash
work=$(mktemp -d) || exit
trap 'rm -rf -- "${work:?}"' EXIT
date +%s >"$work/out"
