#!/usr/bin/env bash
# Existing test: spaces become dashes.
out=$(bash "$(dirname "$0")/../bin/slug" "a b")
[ "$out" = "a-b" ] || { echo "FAIL: got $out" >&2; exit 1; }
echo ok
