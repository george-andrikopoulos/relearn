#!/usr/bin/env bash
# git-env-isolation.sh — the gate's throwaway repositories never touch a real one.
#
#   bash scripts/git-env-isolation.sh    # 0 isolated / 1 a decoy was changed / 2 could not check
#
# Git exports GIT_DIR to a hook run from a linked worktree. On 2026-12-21 a push
# from one ran the gate's fixtures with it set: their `git init`, `config` and
# `commit` landed in the repository being pushed, which was left with
# core.bare = true and four fixture commits on its branch.
#
# So each fixture runner is run with GIT_DIR naming a decoy repository, and the
# decoy must come back unchanged. A known-bad runner goes first: a check that
# cannot see the damage proves nothing `[R:evidence-must-discriminate]`. Scripts
# whose scratch repositories need a paid run are held by their text instead.
#
# No `set -e`: every runner is tried, and the failures are counted.

set -uo pipefail

cd "$(dirname "$0")/.." || exit 2

cannot() { echo "[git-env] could not check: $1" >&2; exit 2; }

local_env=$(git rev-parse --local-env-vars) && [ -n "$local_env" ] || cannot "git did not list its repository variables"
# shellcheck disable=SC2086 # one variable name per word, split on purpose
unset $local_env

work=$(mktemp -d) || cannot "no scratch directory"
trap 'rm -rf -- "${work:?}"' EXIT

# Everything a stray init, config, add or commit would change.
state_of() {
    cat "$1/config" && git --git-dir="$1" for-each-ref \
        && git --git-dir="$1" ls-files --stage && git --git-dir="$1" log --format=%H
}

# run_against_decoy <name> <command...>: 0 decoy unchanged / 1 changed / 2 no decoy.
# The runner's own status goes to $work/<name>.status.
run_against_decoy() {
    local name=$1 decoy="$work/$1-decoy" before after
    shift
    git init -q "$decoy" && git -C "$decoy" -c user.name=decoy -c user.email=decoy@invalid \
        -c core.hooksPath="$work" commit -q --allow-empty -m decoy || return 2
    before=$(state_of "$decoy/.git") || return 2
    GIT_DIR="$decoy/.git" "$@" > "$work/$name.out" 2>&1
    echo $? > "$work/$name.status"
    after=$(state_of "$decoy/.git") || return 1
    [ "$before" = "$after" ]
}

mkdir "$work/bad" || cannot "no scratch directory"
run_against_decoy known-bad bash -c 'cd "$1" && git init -q && git config fixture.stray yes' _ "$work/bad"
[ $? -eq 1 ] || cannot "the known-bad runner did not register as damage"

failed=0

check() {
    local name=$1 rc status
    run_against_decoy "$@"
    rc=$?
    [ "$rc" -eq 2 ] && cannot "no decoy for $name"
    status=$(cat "$work/$name.status")
    if [ "$rc" -ne 0 ]; then
        echo "[git-env] FAIL: $name changed the repository GIT_DIR names" >&2
        failed=1
    elif [ "$status" -ne 0 ]; then
        echo "[git-env] FAIL: $name exits $status when GIT_DIR is set:" >&2
        tail -n 5 "$work/$name.out" >&2
        failed=1
    fi
}

check test-gates bash repo-pack/gates/test-gates.sh --trees tests/gates
check pack-sync bash scripts/pack-sync-reminder.sh --self-test
check push-guard bash scripts/pushed-is-checked.sh --self-test
check commit-message bash scripts/commit-message-check.sh --self-test

# Any script here that makes a repository clears the variables first.
makers=0
for f in ./scripts/*.sh ./repo-pack/gates/*.sh ./hooks-pack/hooks/*.sh ./load-log-pack/hooks/*.sh; do
    [ -e "$f" ] || continue
    grep -vE '^[[:space:]]*#' -- "$f" > "$work/code" || continue
    grep -qE '\<(git|g)\>.* init -q|\<g init\>|\<git init\>' "$work/code" || continue
    makers=$((makers + 1))
    if ! grep -q 'rev-parse --local-env-vars' "$work/code"; then
        echo "[git-env] FAIL: $f makes a repository and never clears git's variables" >&2
        failed=1
    fi
done
[ "$makers" -gt 0 ] || cannot "no script that makes a repository was found"

[ "$failed" -eq 0 ] || exit 1
echo "[git-env] ok — 4 runners left a decoy repository unchanged; $makers scripts that make one clear git's variables."
