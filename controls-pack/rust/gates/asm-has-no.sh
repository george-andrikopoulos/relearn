#!/usr/bin/env bash
# R:verify-the-abstraction-compiled-away. The claim "this has no X" is read from the emitted code.
# Usage: asm-has-no.sh ASM_FILE FUNCTION WORD...    0 none there / 1 found / 2 no such function
# Get the file: cargo rustc --release --lib -- --emit asm    The function needs #[unsafe(no_mangle)].
# Words worth a claim: panic_bounds_check  __rust_alloc  memcpy  idiv
# A function that is absent was optimised away: that is reported, and never taken for "no cost".
set -u
file=$1 function=$2; shift 2
body=$(awk -v f="$function" '{ sub(/\r$/, "") } $0 ~ "^_?" f ":" { on = 1; next } on && /^[A-Za-z_][^ ]*:/ { exit } on' "$file")
[ -n "$body" ] || { echo "$function is not in $file: optimised away, inlined or misspelt" >&2; exit 2; }
bad=0
for word in "$@"; do
  if grep -q -- "$word" <<<"$body"; then echo "$function: R:verify-the-abstraction-compiled-away - $word is still there"; bad=1; fi
done
exit $bad
