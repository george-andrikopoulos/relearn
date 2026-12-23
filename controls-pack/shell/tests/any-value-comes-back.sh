#!/usr/bin/env bash
# R:a-value-in-a-pattern-is-a-pattern, R:a-value-is-printed-with-printf, R:quote-every-expansion,
# R:never-build-a-command-from-text
# Usage: any-value-comes-back.sh SCRIPT. SCRIPT is called as `SCRIPT set KEY VALUE` and `SCRIPT get KEY` in an
# empty folder. Law: for every value v, get after set gives v, and the neighbour keeps its value.
# 0: holds for every value. 1: does not, with the value. 2: could not check.
set -uo pipefail                       # no set -e: each status below is read
script=$(realpath -- "${1:?script}") || exit 2
[ -f "$script" ] || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
cd "$work" || exit 2
values=(plain 'two  words' ' lead' '*' '.*' '[a-z]' 'a&b' 'a/b' 'a|b' 'a#b' 'a\nb' 'a\1b' '\' -n -e --
    "it's" 'say "x"' '$HOME' '$(touch owned)' '`touch owned`' ';touch owned' '100%d' '%s' 'é' '~' '!x' 'a=b' '^a$')
chars=(a . '*' '[' ']' '&' / '\' '$' '"' "'" ' ' '|' ';' '(' ')' '%' - '#' '!' '~' '{' '}' '?' '+' '^' '=')
RANDOM=${SEED:-1}
for ((i = 0; i < ${RANDOM_VALUES:-20}; i++)); do
    v=
    for ((j = 0; j < 1 + RANDOM % 6; j++)); do v+=${chars[RANDOM % ${#chars[@]}]}; done
    values+=("$v")
done
bash "$script" set neighbour kept || { echo "set failed for a plain value" >&2; exit 2; }
bad=0
for v in "${values[@]}"; do
    bash "$script" set key "$v" >/dev/null 2>&1; rc=$?
    got=$(bash "$script" get key 2>/dev/null; echo x)
    if [ "$rc" -ne 0 ] || { [ "$got" != "$v"$'\nx' ] && [ "$got" != "${v}x" ]; }; then
        printf 'lost: %q came back as %q\n' "$v" "${got%x}"; bad=1; fi
    if [ -e owned ]; then printf 'ran as code: %q\n' "$v"; rm -f -- owned; bad=1; fi
done
[ "$(bash "$script" get neighbour)" = kept ] || { echo "the neighbour changed"; bad=1; }
[ "$bad" -eq 0 ] && echo "${#values[@]} values came back"
exit "$bad"
