#!/bin/bash
# build-matrix.sh TREES MODULE-DIR   Build the module against every kernel it ships to.
#   TREES: a file, one `name<TAB>tree[<TAB>make arguments]` a line. 0 all build / 1 one does not / 2 a tree was not tried
# [R:an-in-kernel-api-is-checked-per-release]
set -u
rc=0; n=0; [ -s "${1-}" ] || { echo "build-matrix: no list of trees" >&2; exit 2; }
while IFS=$'\t' read -r name tree args; do [ -n "$name" ] || continue
	[ -r "$tree/Makefile" ] || { echo "$name NOT-TRIED: no tree"; rc=2; continue; }
	W=$(mktemp -d); cp -r "$2"/. $W/; n=$((n+1))
	if make -C "$tree" M=$W W=1 $args KCFLAGS=-Werror modules >$W/log 2>&1; then echo "$name builds"; else echo "$name FAILS: $(grep -m1 -oE 'error: .*|ERROR: .*' $W/log)"; [ $rc = 2 ] || rc=1; fi
	rm -rf $W
done <"$1"; [ $n -gt 0 ] || rc=2; exit $rc
