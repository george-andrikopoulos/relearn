#!/usr/bin/env bash
# controls-pack.sh — run every control in the controls pack over its own cases.
#
#   bash scripts/controls-pack.sh [--pack <dir>] [language ...]
#   bash scripts/controls-pack.sh --changed <commit>
#   bash scripts/controls-pack.sh --self-test
#
#   0 every control proved / 1 one is not / 2 something could not be checked
#
# Each folder controls-pack/<language>/ carries its own run.sh, which exits 0
# (every case as named), 1 (one is not) or 2 (a tool is missing). This runs them
# all and adds what no run.sh can say about itself:
#
#   - Exit 2 is UNCHECKED and stays UNCHECKED: a toolchain that is not on this
#     machine proved nothing, and is never counted with the proved ones
#     `[R:verdict-survives-the-channel]`.
#   - A run.sh that exits 0 must have printed a line for every tag in its
#     controls.tsv. A control it forgot would be offered as proved.
#   - A run must leave the folder as it found it. The push guard refuses a dirty
#     checkout, so a stray build directory would block every push.
#
# --changed runs only the folders that differ from <commit>, and names the others
# as NOT RUN. All of them together take many minutes, too long for every push. A
# commit git cannot find runs them all: not knowing is not the same as unchanged.
#
# It says nothing about a project that copied the configuration: that is
# `relearn installed --project <dir>`.

set -u

here=$(cd "$(dirname "$0")/.." && pwd) || exit 2

# Whether the folder holds a change git would report. Outside a repository git
# cannot say, and prints nothing both times.
state_of() { git -C "$1" status --porcelain --untracked-files=all -- . 2>/dev/null; }

# run_folder <folder> <log>: sets `verdict` to PROVED, UNCHECKED or a reason.
run_folder() {
    local folder=$1 log=$2 before after rc tag rest missing="" controls=0
    if [ ! -f "$folder/controls.tsv" ]; then verdict="no controls.tsv"; return; fi
    if [ ! -f "$folder/run.sh" ]; then verdict="no run.sh"; return; fi
    before=$(state_of "$folder")
    bash "$folder/run.sh" > "$log" 2>&1 < /dev/null
    rc=$?
    after=$(state_of "$folder")
    cat "$log"
    if [ "$before" != "$after" ]; then
        verdict="run.sh changed the folder it ran in"
        return
    fi
    case "$rc" in
        0) ;;
        2) verdict=UNCHECKED; return ;;
        *) verdict="run.sh exited $rc"; return ;;
    esac
    # The second test keeps a last line that has no newline.
    while IFS=$'\t' read -r tag rest || [ -n "$tag" ]; do
        tag=${tag#R:}
        case "$tag" in tag | "") continue ;; esac
        controls=$((controls + 1))
        grep -qE "(^|[^a-z0-9-])$tag([^a-z0-9-]|\$)" "$log" || missing="$missing $tag"
    done < "$folder/controls.tsv"
    if [ "$controls" -eq 0 ]; then
        verdict="controls.tsv names no control"
    elif [ -n "$missing" ]; then
        verdict="run.sh exited 0 and printed no line for:$missing"
    else
        verdict=PROVED
    fi
}

# run_pack <pack> [language ...]
run_pack() {
    local pack=$1 log folder name proved="" unchecked="" failed="" verdict
    shift
    if [ "$#" -eq 0 ]; then
        for folder in "$pack"/*/; do
            [ -d "$folder" ] && set -- "$@" "$(basename "$folder")"
        done
    fi
    if [ "$#" -eq 0 ]; then
        echo "UNCHECKED: no language folder in $pack, so nothing ran"
        return 2
    fi
    log=$(mktemp) || return 2
    for name in "$@"; do
        echo "-- $name"
        run_folder "$pack/$name" "$log"
        echo "-- $name: $verdict"
        case "$verdict" in
            PROVED) proved="$proved $name" ;;
            UNCHECKED) unchecked="$unchecked $name" ;;
            *) failed="$failed $name" ;;
        esac
    done
    rm -f -- "$log"
    [ -z "$proved" ] || echo "PROVED on its cases:$proved"
    [ -z "$unchecked" ] || echo "UNCHECKED, not a pass:$unchecked"
    if [ -n "$failed" ]; then
        echo "FAIL:$failed"
        return 1
    fi
    [ -z "$unchecked" ] || return 2
}

# run_changed <pack> <commit>: the folders that differ from the commit, committed,
# staged, edited or new.
run_changed() {
    local pack=$1 base=$2 folder name rc
    local -a run=() same=()
    if ! git -C "$pack" rev-parse -q --verify "$base^{commit}" > /dev/null 2>&1; then
        echo "cannot find $base, so every folder runs"
        run_pack "$pack"
        return
    fi
    for folder in "$pack"/*/; do
        [ -d "$folder" ] || continue
        name=$(basename "$folder")
        if git -C "$folder" diff --quiet "$base" -- . && [ -z "$(state_of "$folder")" ]; then
            same+=("$name")
        else
            run+=("$name")
        fi
    done
    rc=0
    if [ "${#run[@]}" -gt 0 ]; then
        run_pack "$pack" "${run[@]}"
        rc=$?
    fi
    [ "${#same[@]}" -eq 0 ] || echo "NOT RUN, unchanged since $base: ${same[*]}"
    return "$rc"
}

self_test() {
    local tmp bad=0
    tmp=$(mktemp -d) || return 2
    trap 'rm -rf -- "${tmp:?}"' RETURN

    # folder <name> <run.sh body>: one language with two controls.
    folder() {
        mkdir -p "$tmp/$1/lang" || return 2
        printf 'tag\tkind\nR:one\tlint\ntwo\tlint\n' > "$tmp/$1/lang/controls.tsv"
        printf '%s\n' "$2" > "$tmp/$1/lang/run.sh"
    }
    # expect <name> <exit> <text the last lines must hold>
    expect() {
        local out got
        out=$(run_pack "$tmp/$1" 2>&1)
        got=$?
        if [ "$got" -ne "$2" ] || ! grep -qF "$3" <<< "$out"; then
            echo "controls-pack self-test FAILED: $1 exited $got, wanted $2 and: $3"
            bad=1
        fi
    }

    folder named 'echo "R:one ok"; echo "two ok"'
    folder missing-tool 'echo "R:one"; echo "two"; exit 2'
    folder disagrees 'echo "R:one"; echo "two"; exit 1'
    folder forgets 'echo "R:one ok"; echo "two-more ok"'
    folder no-newline 'echo "one ok"'
    folder no-rows 'echo ok'
    printf 'tag\tkind\n' > "$tmp/no-rows/lang/controls.tsv"
    folder no-runner ''
    rm -f -- "$tmp/no-runner/lang/run.sh"
    mkdir -p "$tmp/empty"
    folder dirties 'echo "R:one ok"; echo "two ok"; echo x > "$(dirname "$0")/left"'
    git -C "$tmp/dirties" init -q 2>/dev/null || return 2
    folder mixed 'echo "R:one ok"; echo "two ok"'
    mkdir -p "$tmp/mixed/other"
    cp "$tmp/missing-tool/lang/"* "$tmp/mixed/other/"

    # The refusals first: a runner that cannot fail proves nothing.
    printf 'tag\tkind\none\tlint\nthree\tlint' > "$tmp/no-newline/lang/controls.tsv"
    expect no-newline 1 "printed no line for: three"
    expect disagrees 1 "FAIL: lang"
    expect forgets 1 "printed no line for: two"
    expect no-runner 1 "no run.sh"
    expect no-rows 1 "names no control"
    expect dirties 1 "changed the folder"
    expect missing-tool 2 "UNCHECKED, not a pass: lang"
    expect empty 2 "nothing ran"
    expect mixed 2 "PROVED on its cases: lang"
    expect named 0 "PROVED on its cases: lang"

    # --changed: only the folder that differs runs, and an unknown commit runs all.
    folder since 'echo "R:one ok"; echo "two ok"'
    cp -r "$tmp/since/lang" "$tmp/since/other"
    git -C "$tmp/since" init -q && git -C "$tmp/since" add -A &&
        git -C "$tmp/since" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false \
            -c core.hooksPath=/dev/null commit -q -m base || return 2
    # expect_since <commit> <exit> <text wanted> <text refused>
    expect_since() {
        local out got
        out=$(run_changed "$tmp/since" "$1" 2>&1)
        got=$?
        if [ "$got" -ne "$2" ] || ! grep -qF -- "$3" <<< "$out" || grep -qF -- "$4" <<< "$out"; then
            echo "controls-pack self-test FAILED: --changed $1 exited $got, wanted $2, and: $3"
            bad=1
        fi
    }
    expect_since HEAD 0 "NOT RUN, unchanged since HEAD: lang other" "-- lang"
    printf 'exit 1\n' > "$tmp/since/lang/run.sh"
    expect_since HEAD 1 "FAIL: lang" "-- other"
    expect_since no-such-commit 1 "PROVED on its cases: other" "NOT RUN"

    [ "$bad" -eq 0 ] || return 1
    echo "controls-pack self-test ok: 6 refused, 3 unchecked, 1 proved, 3 by what changed."
}

# Git exports GIT_DIR to a hook run from a linked worktree, and `git -C` below
# would then answer about that repository.
if local_env=$(git rev-parse --local-env-vars 2>/dev/null); then
    # shellcheck disable=SC2086 # one variable name per word, split on purpose
    unset $local_env
fi

case "${1:-}" in
    --self-test) self_test; exit $? ;;
    --pack)
        [ "$#" -ge 2 ] || { echo "usage: controls-pack.sh [--pack <dir>] [language ...]" >&2; exit 2; }
        pack=$2
        shift 2
        ;;
    --changed)
        [ "$#" -eq 2 ] || { echo "usage: controls-pack.sh --changed <commit>" >&2; exit 2; }
        run_changed "$here/controls-pack" "$2"
        exit $?
        ;;
    -*) echo "usage: controls-pack.sh [--pack <dir>] [language ...] | --changed <commit> | --self-test" >&2; exit 2 ;;
    *) pack="$here/controls-pack" ;;
esac
run_pack "$pack" "$@"
