#!/usr/bin/env bash
# pushed-is-checked.sh — refuse a push whose commits are not what the gates checked.
#
#   bash scripts/pushed-is-checked.sh < <pre-push stdin>   # 0 same / 1 differs / 2 could not check
#   bash scripts/pushed-is-checked.sh --self-test          # the probe, both directions
#
# Every gate in .githooks/pre-push reads the checkout on disk: the banned-name
# scan, the downstream layer check (RELEARN_RULES="$ROOT/rules"), the money scan
# and scripts/check.sh. A push sends commits. The two are the same only when
# every pushed ref is HEAD and the working tree is clean, so this runs first and
# refuses anything else.
#
# Both wrong verdicts happened or could. On 2026-12-21, `git push origin
# rules/kernel-domains:main` from a checkout still on the old main was refused,
# wrongly, with the branch's new homes reported as orphans. The other direction
# passes wrongly: a branch whose gate was never run, pushed from a checkout that
# passes. An uncommitted edit does the same, in either direction, because the
# gate sees it and the push does not.
#
# Untracked files count as dirty: a new rule file or a new test is read by the
# gate whether or not it is committed. Ignored files do not.
#
# It reports a ref name and a count, never a file name: a path in this public
# repository's tree can carry what the banned-name gate exists to stop
# `[R:report-the-hit-not-the-match]`.
#
# --self-test builds a throwaway repository and checks every case below. A
# guard that has stopped refusing fails scripts/check.sh rather than going quiet
# `[R:guarantee-needs-a-reader]`.
#
# No `set -e`: every status is read where it is produced.

set -uo pipefail

# Reads pre-push lines (<local ref> <local sha> <remote ref> <remote sha>) on stdin.
guard() {
    local input head dirty local_ref local_sha remote_ref remote_sha commit refused=0
    input=$(cat)
    head=$(git rev-parse --verify -q HEAD) || { echo "[pushed-is-checked] could not read HEAD" >&2; return 2; }

    while read -r local_ref local_sha remote_ref remote_sha; do
        [ -n "${local_ref:-}" ] || continue
        # A delete pushes no commits, so there is nothing a gate could have checked.
        [[ -z "${local_sha:-}" || "$local_sha" =~ ^0+$ ]] && continue
        # An annotated tag names a tag object; the gate checked the commit under it.
        commit=$(git rev-parse --verify -q "${local_sha}^{commit}") || {
            echo "[pushed-is-checked] BLOCKED: $local_ref is not a commit this check can compare." >&2
            refused=1
            continue
        }
        if [ "$commit" != "$head" ]; then
            echo "[pushed-is-checked] BLOCKED: $local_ref -> $remote_ref pushes ${commit:0:7}, but this checkout is at ${head:0:7}." >&2
            refused=1
        fi
    done <<<"$input"

    if [ "$refused" -ne 0 ]; then
        echo "[pushed-is-checked] The gates check this checkout, not the commits being pushed." >&2
        echo "[pushed-is-checked] Check out what you push (a worktree on that branch will do), then push from there." >&2
        return 1
    fi

    dirty=$(git status --porcelain --untracked-files=normal) || { echo "[pushed-is-checked] could not read the working tree's status" >&2; return 2; }
    if [ -n "$dirty" ]; then
        echo "[pushed-is-checked] BLOCKED: $(printf '%s\n' "$dirty" | wc -l | tr -d ' ') path(s) differ from HEAD (run git status)." >&2
        echo "[pushed-is-checked] The gates would read them and the push would not send them: commit or stash them, then push." >&2
        return 1
    fi
    return 0
}

self_test() {
    local tmp failed=0 local_env
    # Git exports GIT_DIR to a hook run from a linked worktree. Inherited here,
    # it would send the commits below to that repository, not the throwaway one.
    local_env=$(git rev-parse --local-env-vars) && [ -n "$local_env" ] || return 2
    # shellcheck disable=SC2086 # one variable name per word, split on purpose
    unset $local_env
    tmp=$(mktemp -d) || return 2
    trap 'rm -rf -- "${tmp:?}"' RETURN
    mkdir -p "$tmp/repo" "$tmp/nohooks"

    g() { git -C "$tmp/repo" -c core.hooksPath="$tmp/nohooks" -c core.autocrlf=false \
              -c user.name=self-test -c user.email=self-test@invalid "$@"; }
    {
        g init -q && echo a > "$tmp/repo/f.txt" && g add f.txt && g commit -q -m one \
            && echo b >> "$tmp/repo/f.txt" && g commit -q -am two \
            && g tag -a v1 -m v1
    } || { echo "[pushed-is-checked] self-test could not build its fixture repository" >&2; return 2; }

    local head old tag zero
    head=$(g rev-parse HEAD) && old=$(g rev-parse HEAD~1) && tag=$(g rev-parse v1) || return 2
    zero=0000000000000000000000000000000000000000

    # expect <name> <want status> <stdin>
    expect() {
        local name=$1 want=$2 input=$3 got
        (cd "$tmp/repo" && printf '%s' "$input" | guard) 2>/dev/null
        got=$?
        if [ "$got" -ne "$want" ]; then
            echo "[pushed-is-checked] self-test FAILED: $name exited $got, wanted $want" >&2
            failed=1
        fi
    }

    # The refusing cases come first: a guard that cannot say no proves nothing.
    expect "a ref that is not HEAD" 1 "refs/heads/other $old refs/heads/main $zero"$'\n'
    expect "HEAD beside a ref that is not" 1 \
        "refs/heads/main $head refs/heads/main $old"$'\n'"refs/heads/other $old refs/heads/other $zero"$'\n'
    echo c >> "$tmp/repo/f.txt"
    expect "HEAD with an uncommitted edit" 1 "refs/heads/main $head refs/heads/main $old"$'\n'
    g checkout -q -- f.txt || return 2
    echo n > "$tmp/repo/new.txt"
    expect "HEAD with an untracked file" 1 "refs/heads/main $head refs/heads/main $old"$'\n'
    rm -f -- "$tmp/repo/new.txt"

    expect "HEAD, clean" 0 "refs/heads/main $head refs/heads/main $old"$'\n'
    expect "an annotated tag on HEAD" 0 "refs/tags/v1 $tag refs/tags/v1 $zero"$'\n'
    expect "a branch delete" 0 "(delete) $zero refs/heads/gone $old"$'\n'
    expect "empty input" 0 ""

    [ "$failed" -eq 0 ] || return 1
    echo "[pushed-is-checked] self-test ok — 4 mismatches refused, 4 matching pushes passed."
    return 0
}

case "${1:-}" in
    --self-test) self_test; exit $? ;;
    "") guard; exit $? ;;
    *) echo "usage: pushed-is-checked.sh [--self-test]" >&2; exit 2 ;;
esac
