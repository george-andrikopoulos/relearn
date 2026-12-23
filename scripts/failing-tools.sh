#!/usr/bin/env bash
# failing-tools.sh — a gate whose tool fails must not pass.
#
#   bash scripts/failing-tools.sh [TREE]   # 0 every case holds / 1 one does not / 2 could not check
#
# TREE is the checkout whose gates are run; this one without it.
#
# Each gate runs once on a clean tree, where it must exit 0. Then it runs again
# for each tool it decides with, and that tool is a stub which exits 127, as a
# missing one does. The gate must then exit anything but 0. A gate that still
# says "clean" has read nothing (`[R:verdict-survives-the-channel]`).
#
# The case-collision write hook is held in both directions. With a tool gone it
# must not block a write, and it must not allow a collision without a word.
#
# Only the tools a verdict depends on are listed. `sed` in a usage message, or
# `wc` in a summary line, may fail and change nothing.

set -u

here=$(cd "$(dirname "$0")/.." && pwd) || exit 2
TREE=$(cd "${1:-$here}" && pwd) || { echo "failing-tools: $1 is not a directory" >&2; exit 2; }
command -v git >/dev/null || { echo "failing-tools: git is missing: nothing was checked" >&2; exit 2; }
# A push from a linked worktree names its repository here, and the fixture
# below is another one.
local_env=$(git rev-parse --local-env-vars) && [ -n "$local_env" ] || exit 2
# shellcheck disable=SC2086 # one variable name per word, split on purpose
unset $local_env
tmp=$(mktemp -d) && [ -d "$tmp" ] || { echo "failing-tools: no scratch directory" >&2; exit 2; }
trap 'rm -rf "$tmp"' EXIT

bad=0
stub() { # <tool>: the folder that shadows it
    mkdir -p "$tmp/stub/$1" && printf '#!/bin/sh\nexit 127\n' > "$tmp/stub/$1/$1" && chmod +x "$tmp/stub/$1/$1"
}
gate() { # <name> <folder> <tools> <command...>
    local name=$1 dir=$2 tools=$3 tool rc
    shift 3
    (cd "$dir" && "$@") > "$tmp/out" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then
        echo "FAIL: $name exits $rc on a clean tree, so its cases show nothing:"
        cat "$tmp/out"
        bad=1
        return
    fi
    for tool in $tools; do
        stub "$tool" || { echo "failing-tools: no stub for $tool" >&2; exit 2; }
        (cd "$dir" && PATH="$tmp/stub/$tool:$PATH" "$@") > "$tmp/out" 2>&1 < /dev/null
        rc=$?
        [ "$rc" -ne 0 ] || { echo "FAIL: $name says clean when $tool fails"; bad=1; }
    done
}

# A checkout every gate below calls clean. `a=b.sh` is a name awk reads as an
# assignment when it is handed over bare.
repo=$tmp/repo
mkdir -p "$repo/src" "$repo/hold" && git -C "$repo" init -q || exit 2
printf '*.sh text eol=lf\n' > "$repo/.gitattributes"
printf '#!/usr/bin/env bash\necho hi\n' | tee "$repo/run.sh" > "$repo/a=b.sh"
printf '# A project\n\nOne paragraph that is long enough to be read and is said once.\n' > "$repo/README.md"
printf '[package]\nname = "x"\n\n[lints.clippy]\npedantic = "deny"\nneedless_pass_by_value = "deny"\n' > "$repo/Cargo.toml"
printf 'pub fn f() {}\n' > "$repo/src/lib.rs"
git -C "$repo" -c core.autocrlf=false add -A 2>/dev/null || exit 2

gates=$TREE/repo-pack/gates
gate eol-gate "$repo" "git xargs awk tr" bash "$gates/executable-text-eol-pinned.sh" .
gate lint-gate "$repo" "git grep awk tr" bash "$gates/pass-by-value-lint-on.sh" .
gate paragraph-gate "$repo" "git grep awk tr" bash "$gates/one-home-paragraph.sh" .
gate commit-dispatcher "$repo" "git grep" bash "$gates/relearn-pre-commit.sh" no-tool-attribution ledger-entry-names-artefact
gate money-scan "$repo" "find sort awk" bash "$TREE/scripts/no-float-money.sh" src

# The banned-name scan reads its own checkout, so it gets one to itself.
mkdir -p "$tmp/names/scripts" && cp "$TREE/scripts/no-banned-names.sh" "$tmp/names/scripts/" || exit 2
printf 'nothing to see\n' > "$tmp/names/notes.md"
printf 'salt = 00ff\n6 %064d\n' 0 > "$tmp/terms"
BANNED_TERMS_FILE=$tmp/terms gate banned-names "$tmp/names" "perl" bash scripts/no-banned-names.sh

# A binary that holds the loader's formula with the numbers this tree assumes.
printf 'var A=4e4,B=.05;function f(w,m){return Math.max(A,Math.round(w*B*k(m)))}var C=12e4;function g(w){return Math.max(C,f(w))}' > "$tmp/loader"
gate loader-constants "$repo" "awk grep sed" bash "$TREE/scripts/loader-constants.sh" --binary "$tmp/loader"

if command -v jq >/dev/null; then
    hook() { # <file to write> <tool or ->: the hook's exit status
        local path=$PATH
        [ "$2" = - ] || { stub "$2"; path="$tmp/stub/$2:$PATH"; }
        printf '{"tool_name":"Write","tool_input":{"file_path":"%s/%s","content":"x"}}' "$repo/hold" "$1" \
            | PATH="$path" bash "$TREE/hooks-pack/hooks/no-case-collision.sh" >/dev/null 2>&1
    }
    : > "$repo/hold/readme.md"
    hook other.md -; [ $? -eq 0 ] || { echo "FAIL: the case hook does not allow a new name"; bad=1; }
    hook README.md -; [ $? -eq 2 ] || { echo "FAIL: the case hook does not block a twin"; bad=1; }
    for tool in tr grep; do
        hook other.md "$tool"
        [ $? -ne 2 ] || { echo "FAIL: the case hook blocks an innocent write when $tool fails"; bad=1; }
        hook README.md "$tool"
        [ $? -ne 0 ] || { echo "FAIL: the case hook allows a twin without a word when $tool fails"; bad=1; }
    done
else
    echo "failing-tools: jq is missing: the write hook was not checked" >&2
    [ "$bad" -ne 0 ] || bad=2
fi

[ "$bad" -ne 0 ] || echo "failing-tools ok: no gate passed with one of its tools gone."
exit "$bad"
