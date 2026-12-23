#!/usr/bin/env bash
# Runs every case. A hit names what must report it (# expect: SCnnnn or sg:<ast-grep id>, # test: script args, with
# @ for the case itself); a clean case must be silent under every check here and pass its test.
# 0: all as named. 1: a disagreement. 2: a tool is missing.
set -uo pipefail                       # no set -e: every case is reported
cd "$(dirname "$0")" || exit 2
SHELLCHECK=${SHELLCHECK:-shellcheck} AST_GREP=${AST_GREP:-ast-grep}
for t in "$SHELLCHECK" "$AST_GREP" git awk; do command -v "$t" >/dev/null || { echo "UNCHECKED $t is missing" >&2; exit 2; }; done
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
bad=0 cases=0 tags=0
say() { echo "  $1: $2"; bad=1; ok=0; }
for dir in cases/*/; do
    tag=$(basename "$dir"); ok=1; tags=$((tags + 1)); hits=0 cleans=0
    for f in "$dir"*.sh; do
        cases=$((cases + 1)); name=${f##*/}
        found=" $("$SHELLCHECK" --rcfile .shellcheckrc -f gcc "$f" | grep -oE 'SC[0-9]+' | sort -u | tr '\n' ' ')"
        found+=$("$AST_GREP" scan -c sgconfig.yml --report-style short "$f" </dev/null 2>/dev/null | grep -oE '(error|warning)\[[a-z0-9-]+\]' | sed -E 's/.*\[(.*)\]/sg:\1/' | sort -u | tr '\n' ' ')
        expect=$(sed -nE 's/\r$//; s/^# expect: //p' "$f") test=$(sed -nE 's/^# test: //p' "$f")
        fixture=$(sed -nE 's/^# fixture: //p' "$f")
        case $name in
            hit*) hits=$((hits + 1)); want=1
                [ -n "$expect$test" ] || say "$name" "names nothing"
                for id in $expect; do
                    case "$found" in *" $id "*) echo "$tag $id" >>"$work/seen" ;; *) say "$name" "$id is silent (reported:$found)" ;; esac
                done ;;
            clean*) cleans=$((cleans + 1)); want=0
                [ -z "${found// /}" ] || say "$name" "reported:$found" ;;
            *) say "$name" "neither hit nor clean"; continue ;;
        esac
        if [ -n "$test" ]; then
            read -r -a cmd <<<"$test"; script=${cmd[0]}; args=("${cmd[@]:1}"); args=("${args[@]/#@/$PWD/$f}")
            here=$work/$cases; mkdir -p "$here"; printf 'b\na\n' >"$here/f"
            if [ -n "$fixture" ]; then export FIXTURE=$PWD/$dir$fixture; else export FIXTURE=$here; fi
            if [ "$script" = fails-with-its-tool.sh ]; then unset FIXTURE; fi
            out=$(cd "$here" && bash "$OLDPWD/tests/$script" "${args[@]}" 2>&1); rc=$?
            if [ "$rc" -eq 2 ]; then echo "UNCHECKED $tag/$name: $script could not check: $out" >&2; exit 2; fi
            if [ "$rc" -ne "$want" ]; then say "$name" "$script gave $rc: $out"
            elif [ "$want" -eq 1 ]; then echo "$tag test:$script" >>"$work/seen"; fi
        fi
    done
    [ "$hits" -gt 0 ] && [ "$cleans" -gt 0 ] || say "$tag" "needs a hit and a clean"
    if [ "$ok" -eq 1 ]; then echo "ok   $tag ($hits hit, $cleans clean)"; else echo "FAIL $tag"; fi
done
# every control of controls.tsv was seen to report a hit
while IFS=$'\t' read -r tag _ ids _; do
    [ "$tag" != tag ] || continue
    for id in $ids; do
        grep -qxF -- "$tag $id" "$work/seen" || { echo "FAIL controls.tsv: $tag: $id was never seen to report"; bad=1; }
    done
done <controls.tsv
[ "$tags" -gt 0 ] || { echo "no case was found" >&2; exit 2; }
echo "$tags tags, $cases cases, $(($(wc -l <controls.tsv) - 1)) controls: $([ "$bad" -eq 0 ] && echo PASS || echo FAIL)"
exit "$bad"
