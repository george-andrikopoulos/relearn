#!/bin/bash
# record-layout.sh OBJ LOADER   Every struct name that both files hold must have one layout.
#   [R:a-bpf-record-is-defined-once]   0 the same / 1 a drift / 2 could not check
# OBJ is the BPF object, LOADER the user-space binary or .o; build both with -g.
set -u
for t in pahole bpftool; do command -v $t >/dev/null || { echo "record-layout: $t is missing" >&2; exit 2; }; done
[ -r "${1-}" ] && [ -r "${2-}" ] || { echo "usage: record-layout.sh OBJ LOADER" >&2; exit 2; }
layout() { pahole -C "$2" "$1" 2>/dev/null | grep -oP '\w+(\[\d+\])*;\s*/\*\s*\d+(:\s*\d+)?\s+\d+ \*/|/\* size: \d+' | tr -s ' \t' ' '; }
bad=0; n=0
for s in $(bpftool btf dump file "$1" | grep -oP "STRUCT '\K\w+" | sort -u); do
	a=$(layout "$1" "$s"); b=$(layout "$2" "$s"); [ -n "$a" ] && [ -n "$b" ] || continue
	n=$((n+1)); [ "$a" = "$b" ] && continue
	echo "record-layout: struct $s differs between $(basename "$1") and $(basename "$2")"; diff <(echo "$a") <(echo "$b") | grep '^[<>]'; bad=1
done
[ $n -gt 0 ] || { echo "record-layout: the two files share no struct name; nothing was compared" >&2; exit 2; }
exit $bad
