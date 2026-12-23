#!/usr/bin/env bash
f() {
    local dir head
    dir=$(mktemp -u) || return
    head=$(git rev-parse HEAD) || return
    printf 'at %s\n' "$head" "$dir"
}
f
