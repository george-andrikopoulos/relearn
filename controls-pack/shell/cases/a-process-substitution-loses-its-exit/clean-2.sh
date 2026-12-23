#!/usr/bin/env bash
# shellcheck disable=SC2312 # the next line reads the status
mapfile -t all < <(git remote)
wait "$!" || exit
echo "${#all[@]}"
