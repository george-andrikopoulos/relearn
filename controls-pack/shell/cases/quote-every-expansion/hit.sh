#!/usr/bin/env bash
# expect: SC2086 SC2068 SC2046 SC2207 SC2089 SC2090 sg:for-over-a-string
f=$1
rm -- $f
printf '%s\n' $@ $(cat list)
files=($(cat list))
opts="--name 'my file'"
printf '%s\n' "${files[@]}" $opts
for x in $opts; do printf "%s\n" "$x"; done
