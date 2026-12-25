#!/usr/bin/env bash
# failing-tools.sh — a gate whose tool fails must not pass.
#
#   bash scripts/failing-tools.sh [--hooks-changed <commit>] [TREE]
#       # 0 every case holds / 1 one does not / 2 could not check /
#       # 3 every case that ran holds, and the write hooks were NOT RUN
#   bash scripts/failing-tools.sh --self-test   # when --hooks-changed leaves them out
#
# TREE is the checkout whose gates are run; this one without it.
#
# --hooks-changed leaves the write hooks out when neither they, nor what emits
# them, nor this script differs from <commit>: they take minutes, and the rest
# seconds. A commit git cannot find runs them: not knowing is not the same as
# unchanged. It cannot see a tool of this machine that was updated, so run the
# script without it after such an update.
#
# Each gate runs once on a clean tree, where it must exit 0. Then it runs again
# for each tool it decides with, and that tool is a stub which exits 127, as a
# missing one does. The gate must then exit anything but 0. A gate that still
# says "clean" has read nothing (`[R:verdict-survives-the-channel]`).
#
# The write hooks are held in both directions. With a tool gone a hook must not
# block an innocent write, and it must not allow one it should stop without a
# word. That holds for `cat` too, with which each hook reads its payload, and for
# the hand-written hooks of the controls pack. The load-log hook blocks
# nothing: it must not exit 0 when it could not log.
#
# Only the tools a verdict depends on are listed. `sed` in a usage message, or
# `wc` in a summary line, may fail and change nothing.

set -u

# What the write hooks' verdicts depend on, in the tree.
HOOK_PARTS="hooks-pack src/emit/hooks.rs scripts/failing-tools.sh"

# hooks_unchanged <tree> <commit>: git says that none of them differs from it,
# committed or not, and that no new file lies among them.
hooks_unchanged() {
    local new
    git -C "$1" rev-parse -q --verify "$2^{commit}" > /dev/null 2>&1 || return 1
    # shellcheck disable=SC2086 # one path per word, split on purpose
    git -C "$1" diff --quiet "$2" -- $HOOK_PARTS > /dev/null 2>&1 || return 1
    # shellcheck disable=SC2086 # as above
    new=$(git -C "$1" ls-files --others -- $HOOK_PARTS 2> /dev/null) || return 1
    [ -z "$new" ]
}

here=$(cd "$(dirname "$0")/.." && pwd) || exit 2
since="" self_test=""
case "${1:-}" in
    --self-test) self_test=yes; shift ;;
    --hooks-changed)
        [ "$#" -ge 2 ] && [ -n "$2" ] || { echo "usage: failing-tools.sh [--hooks-changed <commit>] [TREE]" >&2; exit 2; }
        since=$2
        shift 2
        ;;
    -*) echo "usage: failing-tools.sh [--hooks-changed <commit>] [TREE] | --self-test" >&2; exit 2 ;;
esac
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
if [ -n "$self_test" ]; then
    small=$tmp/small
    mkdir -p "$small/hooks-pack/hooks" "$small/src/emit" "$small/scripts" && git -C "$small" init -q || exit 2
    for file in hooks-pack/hooks/a.sh src/emit/hooks.rs scripts/failing-tools.sh README.md; do
        echo one > "$small/$file" || exit 2
    done
    git -C "$small" config core.autocrlf false
    git -C "$small" add -A && git -C "$small" -c user.name=t -c user.email=t@example.invalid \
        -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -q -m base || exit 2
    asked() { # <what> <left-out|run> <commit>
        local got=run
        hooks_unchanged "$small" "$3" && got=left-out
        [ "$got" = "$2" ] || { echo "failing-tools self-test FAILED: $1: the write hooks are $got, wanted $2"; bad=1; }
    }
    asked "nothing changed" left-out HEAD
    echo two > "$small/README.md"
    asked "another file changed" left-out HEAD
    for file in hooks-pack/hooks/a.sh src/emit/hooks.rs scripts/failing-tools.sh; do
        echo three > "$small/$file"
        asked "$file changed" run HEAD
        git -C "$small" checkout -q -- "$file" || exit 2
    done
    echo new > "$small/hooks-pack/hooks/b.sh"
    asked "a new hook" run HEAD
    rm "$small/hooks-pack/hooks/b.sh" && git -C "$small" rm -q hooks-pack/hooks/a.sh || exit 2
    asked "a hook taken out" run HEAD
    git -C "$small" reset -q --hard || exit 2
    asked "a commit git cannot find" run no-such-commit
    [ "$bad" -ne 0 ] || echo "failing-tools self-test ok: 2 left out, 6 run."
    exit "$bad"
fi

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
mkdir -p "$repo/src" && git -C "$repo" init -q || exit 2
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

# The load-log hook, on a file the loader read.
if command -v jq >/dev/null; then
    printf '{"hook_event_name":"InstructionsLoaded","session_id":"s","file_path":"README.md"}' > "$tmp/loaded.json" || exit 2
    RELEARN_LOAD_LOG=$tmp/load-log.jsonl gate load-log "$repo" "jq cat" \
        bash -c 'bash "$1" < "$2"' _ "$TREE/load-log-pack/hooks/relearn-load-log.sh" "$tmp/loaded.json"
    [ -s "$tmp/load-log.jsonl" ] || { echo "FAIL: the load-log hook logged nothing on a clean tree"; bad=1; }
else
    echo "failing-tools: jq is missing: the load-log hook was not checked" >&2
    [ "$bad" -ne 0 ] || bad=2
fi

# The hand-written hooks of the controls pack. Their own cases bring a payload;
# here none can be read. Each must say so on stderr and exit 1: exit 0 would
# allow the command in silence, and exit 2 would refuse one it knows nothing of.
unread() { # <what> <hook> <payload> [PATH]
    printf '%s' "$3" | PATH="${4:-$PATH}" bash "$2" > "$tmp/out" 2> "$tmp/err"
    rc=$?
    [ "$rc" -eq 1 ] && [ ! -s "$tmp/out" ] && grep -q 'the hook did not run' "$tmp/err" && return
    echo "FAIL: ${2##*/} does not say that $1: exit $rc"
    bad=1
}
if command -v jq >/dev/null; then
    asked=0
    stub cat || { echo "failing-tools: no stub for cat" >&2; exit 2; }
    for hook in "$TREE"/controls-pack/repository/hooks/*.sh; do
        [ -f "$hook" ] || continue
        unread "its payload is empty" "$hook" ""
        unread "its payload is no JSON" "$hook" "not json"
        unread "its payload is no object" "$hook" "[]"
        unread "cat failed" "$hook" '{"tool_name":"Bash"}' "$tmp/stub/cat:$PATH"
        asked=$((asked + 1))
    done
    [ "$asked" -gt 0 ] || { echo "FAIL: no hook of the controls pack was asked"; bad=1; }
else
    echo "failing-tools: jq is missing: the controls pack's hooks were not checked" >&2
    [ "$bad" -ne 0 ] || bad=2
fi

# Every write hook the pack ships, in the folder as it is: a new one is covered on
# the day it is emitted. The pack's own runner brings a payload for each verdict
# and runs what lies beside it, so a stand-in lies there for every hook. At the
# first write of each verdict it asks the real hook again with each tool failing:
# from the tool's first call on, then from its second, until no call is left. A
# tool that is only ever missing fails at the first call, and hides the others.
# Whether a hook agrees with its fixtures is the runner's own question.
left_out=""
if [ -n "$since" ] && hooks_unchanged "$TREE" "$since"; then
    left_out=yes
    echo "NOT RUN, unchanged since $since: the write hooks with a failing tool"
elif command -v jq >/dev/null; then
    hooks=$TREE/hooks-pack/hooks
    hook_tools="cat jq grep awk cut mktemp tr sed basename dirname"
    for tool in $hook_tools; do
        mkdir -p "$tmp/from/$tool" && cat > "$tmp/from/$tool/$tool" << 'EOF' && chmod +x "$tmp/from/$tool/$tool" || exit 2
#!/bin/sh
echo call >> "$SCRATCH/calls"
[ "$(wc -l < "$SCRATCH/calls")" -lt "$FAIL_FROM" ] || exit 127
exec "$REAL" "$@"
EOF
    done
    mkdir -p "$tmp/hooks" && cp "$hooks/test-detectors.sh" "$tmp/hooks/" && : > "$tmp/seen" || exit 2
    cat > "$tmp/stand-in" << 'EOF'
#!/usr/bin/env bash
name=${0##*/}
[ "$(grep -c "^$name " "$SCRATCH/seen")" -lt 2 ] || exit 0
input=$(cat)
ask() { printf '%s' "$input" | bash "$HOOKS/$name" > "$SCRATCH/hook.out" 2> "$SCRATCH/hook.err"; }
silent() { [ ! -s "$SCRATCH/hook.out" ] && [ ! -s "$SCRATCH/hook.err" ]; }
case $input in *'"PreToolUse"'*) ;; *) exit 0 ;; esac
ask
rc=$?
verdict=hit
[ "$rc" -eq 0 ] && silent && verdict=clean
grep -qxF "$name $verdict" "$SCRATCH/seen" && exit 0
echo "$name $verdict" >> "$SCRATCH/seen"
for tool in $HOOK_TOOLS; do
    grep -v '^ *#' "$HOOKS/$name" | grep -qw -- "$tool" || continue
    REAL=$(command -v "$tool") || continue
    from=0
    while :; do
        from=$((from + 1))
        : > "$SCRATCH/calls"
        PATH="$SCRATCH/from/$tool:$PATH" REAL=$REAL FAIL_FROM=$from ask
        again=$?
        [ "$(wc -l < "$SCRATCH/calls")" -ge "$from" ] || break
        if [ "$verdict" = clean ]; then
            [ "$again" -ne 2 ] || echo "FAIL: $name blocks an innocent write when $tool fails from call $from" >> "$SCRATCH/broken"
        elif [ "$again" -eq 0 ] && silent; then
            echo "FAIL: $name allows a write it should stop, without a word, when $tool fails from call $from" >> "$SCRATCH/broken"
        fi
    done
done
exit 0
EOF
    for hook in "$hooks"/*.sh; do
        [ "${hook##*/}" = test-detectors.sh ] || cp "$tmp/stand-in" "$tmp/hooks/${hook##*/}" || exit 2
    done
    : > "$tmp/broken"
    HOOKS=$hooks SCRATCH=$tmp HOOK_TOOLS=$hook_tools bash "$tmp/hooks/test-detectors.sh" > /dev/null 2> "$tmp/out"
    [ ! -s "$tmp/out" ] || { echo "FAIL: the write hooks could not be asked:"; cat "$tmp/out"; bad=1; }
    [ ! -s "$tmp/broken" ] || { cat "$tmp/broken"; bad=1; }
    for hook in "$tmp/hooks"/*.sh; do
        name=${hook##*/}
        [ "$name" = test-detectors.sh ] && continue
        for verdict in hit clean; do
            grep -qxF "$name $verdict" "$tmp/seen" ||
                { echo "FAIL: no fixture gives $name a $verdict, so it was not checked"; bad=1; }
        done
    done
else
    echo "failing-tools: jq is missing: the write hooks were not checked" >&2
    [ "$bad" -ne 0 ] || bad=2
fi

[ "$bad" -eq 0 ] || exit "$bad"
echo "failing-tools ok: no gate passed with one of its tools gone."
[ -z "$left_out" ] || exit 3
