#!/usr/bin/env bash
# expect: SC2094 SC2069
sort f >f
make 2>&1 >log
