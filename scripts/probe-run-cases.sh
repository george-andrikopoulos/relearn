#!/usr/bin/env bash
# probe-run-cases.sh — the probe runner's own money and scratch handling.
#
#   bash scripts/probe-run-cases.sh [RUNNER]   # 0 every case holds / 1 one does not / 2 could not check
#
# RUNNER is the script under test; scripts/probe-run.sh without it.
#
# It starts no model and no build. The runner is copied into a scratch checkout
# and run whole, with a `claude` and a `cargo` of this script's own first on
# PATH: the first writes a transcript, the second answers for `relearn probe`.
# What this cannot see is whether the real `relearn probe judge` prints the row
# the stand-in prints: `tests/probe_judge.rs` holds that.
#
# Until 2026-12-25 a session of unknown cost counted $0, so a run could go on
# past its budget for as long as every session failed.

set -u

here=$(cd "$(dirname "$0")/.." && pwd) || exit 2
runner=${1:-$here/scripts/probe-run.sh}
[ -f "$runner" ] || { echo "probe-run-cases: no $runner" >&2; exit 2; }
for tool in jq git; do
    command -v "$tool" > /dev/null || { echo "probe-run-cases: $tool is missing: nothing was checked" >&2; exit 2; }
done
tmp=$(mktemp -d) && [ -d "$tmp" ] || { echo "probe-run-cases: no scratch directory" >&2; exit 2; }
trap 'rm -rf -- "${tmp:?}"' EXIT

mkdir -p "$tmp/checkout/scripts" "$tmp/bin" "$tmp/home" "$tmp/checkout/tests/probes/stand-in" || exit 2
cp "$runner" "$tmp/checkout/scripts/probe-run.sh" || exit 2
cp "$here/scripts/own-target-dir.sh" "$tmp/checkout/scripts/" || exit 2

# One session. The first says it could not authenticate, the second is the
# preflight, and the others do what $STANDIN_MODE says.
cat > "$tmp/bin/claude" << 'EOF'
#!/usr/bin/env bash
echo session >> "$STANDIN_CALLS"
init='{"type":"system","subtype":"init","skills":["bundled"]}'
result() { printf '{"type":"result","total_cost_usd":%s}\n' "$1"; }
case "$(grep -c . "$STANDIN_CALLS")" in
    1) echo "$init"; result 0; exit 1 ;;
    2) echo "$init"; result 0.01; exit 0 ;;
esac
case "$STANDIN_MODE" in
    known) echo "$init"; result 0.1 ;;
    no-result) echo "$init"; exit 1 ;;
    not-json) echo 'cut off in the mid'; exit 1 ;;
esac
EOF

# `relearn probe`, as far as the runner asks it.
cat > "$tmp/bin/cargo" << 'EOF'
#!/usr/bin/env bash
while [ $# -gt 0 ] && [ "$1" != -- ]; do shift; done
shift
[ "$1" = probe ] || exit 0
what=$2 transcript="" rc=""
while [ $# -gt 0 ]; do
    case $1 in
        --transcript) transcript=$2 ;;
        --run-exit) rc=$2 ;;
    esac
    shift
done
case $what in
    list) printf '#tag\thome\tlayer\tworkspace\tchecker\nR:stand-in\tglobal\tclaude\tempty\t%s\n' "$STANDIN_CHECKER" ;;
    task) echo 'Do the thing.' ;;
    tally) echo 'the tally' ;;
    judge)
        cost="" loaded="" verdict=held
        [ "$rc" != 1 ] || verdict=violated
        if [ -n "$transcript" ]; then
            grep -q '^cut off' "$transcript" && exit 1
            cost=$(sed -n 's/.*"total_cost_usd":\([0-9.]*\).*/\1/p' "$transcript")
            loaded=skill:bundled
        fi
        printf '%s\t%s\t%s\t%s\t\n' "$verdict" "$cost" "" "$loaded" ;;
esac
EOF
chmod +x "$tmp/bin/claude" "$tmp/bin/cargo" || exit 2
# A folder that runs no programs would leave the real ones next on PATH.
unset CLAUDE_CODE_OAUTH_TOKEN
for tool in claude cargo; do
    [ "$(PATH="$tmp/bin:$PATH"; command -v "$tool")" = "$tmp/bin/$tool" ] ||
        { echo "probe-run-cases: the stand-in for $tool cannot run here" >&2; exit 2; }
done

bad=0
# budget <mode> <sessions wanted> <exit wanted> <dollars wanted>
# Four sessions are planned, two samples in each arm, each under a $0.50 cap,
# with $1 for all of them. Baseline and preflight are two sessions more.
budget() {
    local mode=$1 want=$2 code=$3 dollars=$4 rc ran
    rm -f -- "$tmp/calls"
    : > "$tmp/calls"
    PATH="$tmp/bin:$PATH" HOME="$tmp/home" ANTHROPIC_API_KEY=stand-in \
        STANDIN_MODE=$mode STANDIN_CALLS="$tmp/calls" STANDIN_CHECKER=trace \
        bash "$tmp/checkout/scripts/probe-run.sh" --model stand-in --samples 2 \
        --budget-usd 1 --session-budget-usd 0.50 \
        --out "$tmp/out-$mode" --work-root "$tmp/work-$mode" > "$tmp/said" 2>&1
    rc=$?
    ran=$(($(grep -c . "$tmp/calls") - 2))
    if [ "$ran" -ne "$want" ] || [ "$rc" -ne "$code" ] || ! grep -qF "preflight: \$$dollars" "$tmp/said"; then
        echo "FAIL: cost $mode: $ran session(s) ran, exit $rc; wanted $want, exit $code, \$$dollars counted:"
        sed 's/^/    /' "$tmp/said"
        bad=1
    fi
}
budget known 4 0 0.410000
budget no-result 2 1 1.000000
budget not-json 2 1 1.000000

# The self-test of a `run` checker, whole and then with no scratch folder to be
# had. Without one it must stop before it copies: the copy would go into "/". So
# the `cp` here only writes down that it was called.
probe=$tmp/checkout/tests/probes/stand-in
mkdir -p "$probe/workspace" "$probe/cases/held" "$probe/cases/violated" "$tmp/broken" || exit 2
: > "$probe/cases/violated/bad"
printf '[ ! -e "$1/bad" ]\n' > "$probe/check.sh"
printf '#!/bin/sh\nexit 127\n' > "$tmp/broken/mktemp"
printf '#!/bin/sh\necho copied >> "$STANDIN_COPIES"\n' > "$tmp/broken/cp"
chmod +x "$tmp/broken/mktemp" "$tmp/broken/cp" || exit 2
self_test() { # <PATH to use>
    PATH=$1 STANDIN_CHECKER=run STANDIN_COPIES="$tmp/copies" \
        bash "$tmp/checkout/scripts/probe-run.sh" --self-test > "$tmp/said" 2>&1
}
self_test "$tmp/bin:$PATH" || { echo "FAIL: the stand-in probe does not pass the self-test:"; sed 's/^/    /' "$tmp/said"; bad=1; }
: > "$tmp/copies"
self_test "$tmp/broken:$tmp/bin:$PATH" && { echo "FAIL: the self-test passes with no scratch folder"; bad=1; }
[ ! -s "$tmp/copies" ] || { echo "FAIL: with no scratch folder the self-test copies into /"; bad=1; }

[ "$bad" -eq 0 ] || exit 1
echo "probe-run-cases ok: a session of unknown cost counts at its ceiling, a known one at its cost, and no scratch folder stops the self-test."
