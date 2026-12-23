#!/usr/bin/env bash
# R:a-lock-is-taken-in-one-step, R:a-temporary-path-is-private (the clash of two runs)
# Usage: ten-at-once.sh SCRIPT [ARGS]. The script must do its work while it holds the lock and exit
# non-zero when another run has it. Each run gets the same new folder as its current one and as LOCK_DIR.
# 0: one winner in every round. 1: another number. 2: could not check.
set -uo pipefail                       # no set -e: each status below is read
script=$(realpath -- "${1:?script}") || exit 2; shift
[ -f "$script" ] || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
rounds=${ROUNDS:-5}; bad=0
for ((r = 0; r < rounds; r++)); do
    mkdir "$work/$r" || exit 2
    pids=()
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        ( cd "$work/$r" || exit 99
          until [ -e "$work/$r.go" ]; do :; done
          LOCK_DIR=$work/$r exec bash "$script" "$@" ) >/dev/null 2>&1 &
        pids+=("$!")
    done
    sleep 0.3; : >"$work/$r.go" || exit 2
    won=0
    for p in "${pids[@]}"; do if wait "$p"; then won=$((won + 1)); fi; done
    if [ "$won" -ne 1 ]; then echo "round $r: $won winners"; bad=1; fi
done
[ "$bad" -eq 0 ] && echo "one winner in $rounds rounds"
exit "$bad"
