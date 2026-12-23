#!/usr/bin/env bash
# own-target-dir.sh — give this checkout a cargo target directory of its own.
#
#   . scripts/own-target-dir.sh && own_target_dir <checkout root>
#   bash scripts/own-target-dir.sh --self-test     # 0 ok / 1 a case failed / 2 could not check
#
# CARGO_TARGET_DIR may name one directory for every project on the machine.
# Cargo names a crate's test binary by its path inside the workspace, so two
# checkouts of this repository write the same file there, and one can run the
# other's. The tests hold their checkout's path from compile time
# (`env!("CARGO_MANIFEST_DIR")`). On 2026-12-22 a push was refused because the
# cached binary read a worktree that had been deleted. A worktree that still
# existed would have been tested in place of the checkout being pushed.
#
# So a script that runs cargo here calls this first. It replaces a shared
# CARGO_TARGET_DIR with a directory under it named for the checkout's path.
# With none set, cargo's own default, ./target, already belongs to the checkout.
#
# A checkout's directory outlives it: delete relearn-<name>-<number> by hand.

# own_target_dir <checkout root>: 0 set or not needed / 2 no name could be made.
own_target_dir() {
    local root key
    [ -n "${CARGO_TARGET_DIR:-}" ] || return 0
    root=$(cd "$1" && pwd -P) || return 2
    key=$(printf '%s' "$root" | cksum) || return 2
    key="relearn-${root##*/}-${key%% *}"
    # A script started by one that has done this already must not nest another.
    case "$CARGO_TARGET_DIR" in
        */"$key") ;;
        *) export CARGO_TARGET_DIR="${CARGO_TARGET_DIR%/}/$key" ;;
    esac
}

# Two checkouts of one tiny crate, whose test reads the path it was compiled
# with, share one target directory. Each run's binary must be its own checkout's.
self_test() {
    local tmp failed=0 a b again shared
    command -v cargo > /dev/null || { echo "[target-dir] could not check: cargo not found" >&2; return 2; }
    tmp=$(mktemp -d) || return 2
    # shellcheck disable=SC2064 # expand now: tmp is local
    trap "rm -rf -- '${tmp:?}'" RETURN
    shared="$tmp/shared"

    for c in a b; do
        mkdir -p "$tmp/$c/repo/src" || return 2
        printf '[package]\nname = "own_target_probe"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n' > "$tmp/$c/repo/Cargo.toml"
        printf 'fn main() { println!("{}", env!("CARGO_MANIFEST_DIR")); }\n' > "$tmp/$c/repo/src/main.rs"
        # One timestamp for both, so neither checkout looks newer than the other's build.
        touch -t 202001010000 "$tmp/$c/repo/Cargo.toml" "$tmp/$c/repo/src/main.rs"
    done

    # run_in <checkout> <own|shared>: prints the manifest path the binary holds.
    run_in() (
        export CARGO_TARGET_DIR="$shared"
        [ "$2" = shared ] || own_target_dir "$tmp/$1/repo" || exit 2
        cd "$tmp/$1/repo" && cargo run --quiet --offline
    )

    # The damage first: if a shared directory no longer mixes the two, this
    # test proves nothing and the script may no longer be needed.
    a=$(run_in a shared) && b=$(run_in b shared) || { echo "[target-dir] could not check: the probe crate did not build" >&2; return 2; }
    if [ "$a" != "$b" ]; then
        echo "[target-dir] could not check: a shared directory did not mix two checkouts" >&2
        return 2
    fi

    a=$(run_in a own) && b=$(run_in b own) || { echo "[target-dir] could not check: the probe crate did not build" >&2; return 2; }
    case "$a" in *[/\\]a[/\\]repo) ;; *) echo "[target-dir] self-test FAILED: checkout a ran another's binary" >&2; failed=1 ;; esac
    case "$b" in *[/\\]b[/\\]repo) ;; *) echo "[target-dir] self-test FAILED: checkout b ran another's binary" >&2; failed=1 ;; esac

    again=$(export CARGO_TARGET_DIR="$shared"; own_target_dir "$tmp/a/repo"; one=$CARGO_TARGET_DIR
            own_target_dir "$tmp/a/repo"; [ "$one" = "$CARGO_TARGET_DIR" ] && [ "$one" != "$shared" ] && echo same)
    [ "$again" = same ] || { echo "[target-dir] self-test FAILED: a second call moved the directory" >&2; failed=1; }

    again=$(unset CARGO_TARGET_DIR; own_target_dir "$tmp/a/repo"; echo "${CARGO_TARGET_DIR-unset}")
    [ "$again" = unset ] || { echo "[target-dir] self-test FAILED: a directory was set where none was shared" >&2; failed=1; }

    # Every other script here that runs cargo calls it.
    local f code callers=0
    for f in "$(dirname "${BASH_SOURCE[0]}")"/*.sh; do
        [ "${f##*/}" != own-target-dir.sh ] || continue
        code=$(grep -vE '^[[:space:]]*#' -- "$f") || continue
        grep -qE '\<cargo (run|test|build|clippy|check)\>' <<< "$code" || continue
        callers=$((callers + 1))
        grep -qE '(^|&& )own_target_dir ' <<< "$code" || {
            echo "[target-dir] self-test FAILED: ${f##*/} runs cargo and never calls own_target_dir" >&2
            failed=1
        }
    done
    [ "$callers" -gt 1 ] || { echo "[target-dir] could not check: no script that runs cargo was found" >&2; return 2; }

    [ "$failed" -eq 0 ] || return 1
    echo "[target-dir] self-test ok — a shared directory mixed two checkouts, their own did not; a repeat and an unset one changed nothing; $callers scripts that run cargo call it."
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
    case "${1:-}" in
        --self-test) self_test; exit $? ;;
        *) echo "usage: own-target-dir.sh --self-test (or source it)" >&2; exit 2 ;;
    esac
fi
