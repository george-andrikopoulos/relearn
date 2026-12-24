#!/bin/bash
# ioctl-layout.sh HEADER [CC-ARGS...]   Every structure of a user-space header has one layout with -m32 and with -m64.
#   0 the same / 1 one differs / 2 could not check      [R:an-ioctl-struct-is-the-same-for-32-bit]
# Nothing is linked or run, so no 32-bit libc is needed: an empty gnu/stubs-32.h stands in for it.
set -u; h=${1-}; [ -r "$h" ] || { echo "usage: ioctl-layout.sh HEADER [CC-ARGS...]" >&2; exit 2; }; shift
for t in gcc pahole; do command -v $t >/dev/null || { echo "ioctl-layout: $t is missing" >&2; exit 2; }; done
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; mkdir "$W/gnu"; : >"$W/gnu/stubs-32.h"; bad=0; n=0
s=$(perl -0777 -ne 's{/\*.*?\*/|//[^\n]*}{}gs; while (/\bstruct\s+(\w+)\s*\{/g) { print "$1\n" }' "$h" | sort -u); [ -n "$s" ] || { echo "ioctl-layout: $h defines no named structure" >&2; exit 2; }
{ printf '#include "%s"\n' "$(realpath "$h")"; for x in $s; do echo "struct $x v_$x;"; done; } >$W/l.c
for m in 32 64; do gcc -m$m -g -c -D__user= -idirafter "$W" -I"/usr/include/$(gcc -dumpmachine)" "$@" $W/l.c -o $W/$m.o 2>$W/e || { echo "ioctl-layout: $h does not compile with -m$m: $(grep -m1 error $W/e)" >&2; exit 2; }; done
lay() { pahole -C "$2" $W/$1.o 2>/dev/null | grep -oP '\w+(\[\d+\])*;\s*/\*\s*\d+(:\s*\d+)?\s+\d+ \*/|/\* size: \d+' | tr -s ' \t' ' '; }
for x in $s; do a=$(lay 32 $x); b=$(lay 64 $x); [ -n "$b" ] || continue; n=$((n+1)); [ "$a" = "$b" ] && continue
	echo "ioctl-layout: struct $x is $(grep -oP 'size: \K\d+' <<<"$a") bytes with -m32 and $(grep -oP 'size: \K\d+' <<<"$b") with -m64; first: $(diff <(echo "$a") <(echo "$b") | grep -m1 '^>' | cut -c3-)"; bad=1; done
[ $n -gt 0 ] || { echo "ioctl-layout: no layout was read" >&2; exit 2; }
exit $bad
