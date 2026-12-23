#!/usr/bin/env bash
# expect: SC2059 sg:echo-of-a-value
v=$1
echo "$v"
printf "$v"
