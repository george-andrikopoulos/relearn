#!/usr/bin/env bash
# expect: SC2115 sg:destructive-path-unproved
rm -rf -- "$1/"*
rm -rf -- "$dir/"*
