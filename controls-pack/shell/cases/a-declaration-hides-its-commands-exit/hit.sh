#!/usr/bin/env bash
# expect: SC2155 SC2312 sg:declared-with-its-command
f() {
    declare -r now=$(date)
    local dir=$(mktemp -u)
    printf 'at %s\n' "$(git rev-parse HEAD)" "$dir" "$now"
}
f
command export later=$(date)
