#!/usr/bin/env bash
# expect: sg:guessable-tmp-path
t=/tmp/build.$$
date +%s >"$t"
date +%s >/tmp/build.log
