#!/usr/bin/env bash
# test: ten-at-once.sh @
lock=${LOCK_DIR:?}/lock
mkdir "$lock" 2>/dev/null || exit 1
trap 'rmdir -- "$lock"' EXIT
sleep 3
