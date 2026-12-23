#!/usr/bin/env bash
# expect: sg:lock-tested-then-made
# test: ten-at-once.sh @
lock=${LOCK_DIR:?}/lock
if [ -e "$lock" ]; then exit 1; fi
touch "$lock"
sleep 0.5
