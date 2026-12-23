#!/usr/bin/env bash
# expect: SC2029 SC2156 sg:eval-of-a-value sg:shell-c-with-a-value
f=$1
eval "process $f"
bash -c "process $f"
ssh host "process $f"
find . -exec sh -c 'process {}' ';'
