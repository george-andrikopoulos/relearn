#!/bin/bash
# same-output.sh RATTLE-PROGRAM RUSTC-PROGRAM [ARGUMENT...] <INPUT   The same source through both compilers.
#   0 the same output and exit / 1 not / 2 could not run             [R:the-rust-dialect-is-not-rust]
[ -x "${1-}" ] && [ -x "${2-}" ] || { echo "usage: same-output.sh RATTLE-PROGRAM RUSTC-PROGRAM [ARGUMENT...]" >&2; exit 2; }
a=$1; b=$2; shift 2; W=$(mktemp -d) || exit 2; trap 'rm -rf "${W:?}"' EXIT; if [ -t 0 ]; then : >"$W/in"; else cat >"$W/in"; fi
"$a" "$@" <"$W/in" >"$W/a" 2>/dev/null; ra=$?; "$b" "$@" <"$W/in" >"$W/b" 2>/dev/null; rb=$?
[ $ra = $rb ] && cmp -s "$W/a" "$W/b" && exit 0
echo "same-output: Rattle and rustc differ (exit $ra and $rb): $(diff "$W/a" "$W/b" | grep '^[<>]' | head -4 | tr '\n' ' ')"; exit 1
