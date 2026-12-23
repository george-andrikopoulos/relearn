#!/usr/bin/env bash
# expect: SC2071 SC2080 sg:arithmetic-as-a-statement sg:date-part-in-arithmetic
set -e
n=0
((n++))
[[ $n > 9 ]] && echo big
[ "$n" > 9 ] && echo big
echo "$((08 + 1))" "$(($(date +%m) + 1))"
