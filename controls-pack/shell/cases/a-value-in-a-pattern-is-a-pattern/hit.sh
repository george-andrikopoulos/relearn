#!/usr/bin/env bash
# expect: SC2295 SC2053 sg:value-in-a-sed-script sg:value-as-a-grep-pattern
v=$1
grep "$v" list
sed "s/1/$v/" list
echo "at ${PWD#$v}"
[[ $PWD == $v ]] && echo same
