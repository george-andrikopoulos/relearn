#!/usr/bin/env bash
# check.sh — the local gate, replacing hosted CI.
#
#   bash scripts/check.sh
#
# Hosted CI was switched off on 2026-10-26: GitHub Actions is disabled for the
# repository and .github/workflows/ci.yml no longer runs. This script runs the
# stages that workflow ran, with the same flags, and .githooks/pre-push runs it
# on every push (Gate 4), so the push is still the event that grades a change
# `[R:signal-needs-a-consequence]`.
#
# Unlike CI, every stage runs even when an earlier one fails, so one failure
# never hides another. Each stage's own exit status is printed, nothing is
# piped, and the script exits 1 if any stage failed `[R:verdict-survives-the-channel]`.
#
# CI ran on Ubuntu and on Windows because a break that shows on one OS only is
# real here (`[R:xplat-fixtures]`). This script runs wherever it is invoked, so
# a push from Windows grades Windows only; run it from a Linux shell (WSL counts)
# before a change that touches paths, line endings or process spawning.
#
# The banned-name gate is not a stage: it needs a machine-local term list and
# stays a separate pre-push gate (Gate 1), exactly as it was never a CI step.

set -u

cd "$(dirname "$0")/.." || exit 2

# A CARGO_TARGET_DIR shared by every checkout let this gate run a test binary
# built in another one (2026-12-22), so this checkout builds in its own.
. scripts/own-target-dir.sh && own_target_dir . || {
    echo "FAIL: could not give this checkout its own target directory"
    exit 2
}
echo "target directory: ${CARGO_TARGET_DIR:-./target}"

failed=()

stage() {
    local name=$1
    shift
    echo "== $name: $*"
    "$@"
    local rc=$?
    echo "== $name exit $rc"
    if [ "$rc" -ne 0 ]; then
        failed+=("$name")
    fi
}

stage rustfmt cargo fmt --check
stage clippy cargo clippy --all-targets -- -D warnings
# The library as a library user builds it: without the `cli` feature, so
# no clap, and no code only the binary reaches.
stage clippy-lib-only cargo clippy --lib --no-default-features -- -D warnings
stage test cargo test
# The project layer is named for the --out directory unless a layer is given, so a
# clone or worktree not called `relearn` would read this repository's own layer as
# an orphan. Found by the first Linux run (2026-11-02), from a clone named otherwise.
stage verify cargo run --quiet -- verify --rules-layer project=relearn
stage verify-copilot-pack cargo run --quiet -- verify --targets copilot --out copilot-pack
stage verify-claude-pack cargo run --quiet -- verify --targets claude-shared --out claude-pack
stage verify-hooks-pack cargo run --quiet -- verify --targets hooks --out hooks-pack
stage verify-rules-pack cargo run --quiet -- verify --targets claude-rules --rules-layer user --out rules-pack
stage verify-load-log-pack cargo run --quiet -- verify --targets load-log --out load-log-pack
stage verify-repo-pack cargo run --quiet -- verify --targets repo --out repo-pack
# This repository's own share of a session's load set, against the project budget
# in ARCHITECTURE.md's decisions log (2026-10-31). Hermetic: no user directory, no
# ancestors. It is the charter growing that it exists to catch.
stage load-budget cargo run --quiet -- budget --project . --project-only --as relearn --project-budget 40000
# The production path for detectors: every fixture through the generated
# scripts, because the hook is `grep -E` and `relearn check` is not. Exits 2,
# a failed stage, when `jq` is missing: no fixture ran, which is not a pass.
stage hooks-pack-fixtures bash hooks-pack/hooks/test-detectors.sh
# The load-log hook on the production path: synthetic payloads through the
# generated script. Exit 2 means jq is missing, which is DISARMED, not a pass.
stage load-log-fixtures bash load-log-pack/hooks/test-load-log.sh
# The fixture repositories the stages below make, with GIT_DIR naming a decoy, as
# git sets it for a push from a linked worktree. The decoy must not change.
stage git-env-isolation bash scripts/git-env-isolation.sh
# Repository gates on the production path: every fixture's records through the
# generated awk judge, and every gate run whole over a synthetic checkout built
# from tests/gates/. Exit 2 means git is missing: no tree ran, not a pass.
stage repo-pack-fixtures bash repo-pack/gates/test-gates.sh --trees tests/gates
# The gates above and below, each run again with one of its tools failing: none
# may then say clean. The write hooks take minutes, so they run only when this
# push changes them, what emits them or the script (exit 3: left out).
stage failing-tools-self-test bash scripts/failing-tools.sh --self-test
tools_verdict="failing tools"
echo "== failing-tools: bash scripts/failing-tools.sh --hooks-changed origin/main"
bash scripts/failing-tools.sh --hooks-changed origin/main
rc=$?
echo "== failing-tools exit $rc"
case "$rc" in
    0) ;;
    3) tools_verdict="failing tools (the write hooks NOT RUN: unchanged since origin/main)" ;;
    *) failed+=("failing-tools") ;;
esac
# The controls pack: each language's hit and clean cases through its own tools.
# Exit 2 is a toolchain this machine does not have. It fails nothing, because no
# machine holds all of them, and it is printed at the end as unchecked.
stage controls-pack-self-test bash scripts/controls-pack.sh --self-test
pack_verdict="controls pack"
# Only the folders this push changes: all of them take many minutes. Run
# `bash scripts/controls-pack.sh` by hand for the whole pack.
echo "== controls-pack: bash scripts/controls-pack.sh --changed origin/main"
bash scripts/controls-pack.sh --changed origin/main
rc=$?
echo "== controls-pack exit $rc"
case "$rc" in
    0) ;;
    2) pack_verdict="" ;;
    *) failed+=("controls-pack") ;;
esac
# This repository's own checkout through the eol gate. It found five unpinned
# shell fixtures the day it was built (2026-11-01).
stage eol-gate bash repo-pack/gates/executable-text-eol-pinned.sh .
# This repository's root through the root-documents gate: the five files and
# nothing else (`[R:five-files-no-more]`, partial since 2026-11-02).
stage root-documents-gate bash repo-pack/gates/five-root-documents.sh .
stage lint cargo run --quiet -- lint --deny error
stage money-self-test bash scripts/no-float-money.sh --self-test
stage money-scan bash scripts/no-float-money.sh
stage pack-sync-self-test bash scripts/pack-sync-reminder.sh --self-test
# The push guard (pre-push Gate 0) on its refusing and its passing cases: a
# guard that has stopped refusing a push of something other than this checkout
# would leave every gate here checking the wrong tree, silently.
stage push-guard-self-test bash scripts/pushed-is-checked.sh --self-test
# Two checkouts of one crate sharing a target directory: mixed when they share
# it, each its own once own-target-dir.sh is called. Exit 2: could not check.
stage target-dir-self-test bash scripts/own-target-dir.sh --self-test
# The commit-msg hook: real commits in a throwaway repository, an assistant
# trailer refused and other messages made. Exit 2 means it could not check.
stage commit-message-self-test bash scripts/commit-message-check.sh --self-test
# The loader constants `relearn budget` assumes, re-read from the installed
# Claude Code, so an upgrade that changes them fails the next push instead of
# going unnoticed. The self-test is hermetic; the real read needs an install,
# and a machine without one is told it was not checked rather than passed. So is
# a compiled install (exit 3, from 2.1.346): it carries the loader but no source
# to read. Exit 2 — a formula that changed shape in readable source — still fails.
stage loader-constants-self-test bash scripts/loader-constants.sh --self-test
loader_verdict="loader constants"
if claude_bin=$(bash scripts/loader-constants.sh --find); then
    echo "== loader-constants: bash scripts/loader-constants.sh --binary $claude_bin"
    bash scripts/loader-constants.sh --binary "$claude_bin"
    rc=$?
    echo "== loader-constants exit $rc"
    case "$rc" in
        0) ;;
        3) loader_verdict=""
           echo "== loader-constants: the installed Claude Code is compiled — UNCHECKED, not a pass" ;;
        *) failed+=("loader-constants") ;;
    esac
else
    loader_verdict=""
    echo "== loader-constants: no Claude Code install found on this machine — UNCHECKED, not a pass"
fi
# The Devin port against the skill it was written from, section by section. The
# port is read on every machine. The skill is not in this repository, so without
# it (exit 3) this says UNCHECKED.
stage devin-port-drift-self-test bash scripts/devin-port-drift.sh --self-test
port_verdict="devin port"
echo "== devin-port-drift: bash scripts/devin-port-drift.sh"
bash scripts/devin-port-drift.sh
rc=$?
echo "== devin-port-drift exit $rc"
case "$rc" in
    0) ;;
    3) port_verdict="" ;;
    *) failed+=("devin-port-drift") ;;
esac
# Every probe checker over its committed held and violated cases. No model call:
# a checker that cannot say `violated` about a known-bad session measures nothing.
stage probe-self-test bash scripts/probe-run.sh --self-test
# The runner whole, with stand-ins for the model and the build: a session whose
# cost is not known counts at its ceiling, so the budget is never passed.
stage probe-run-cases bash scripts/probe-run-cases.sh

if [ "${#failed[@]}" -eq 0 ]; then
    echo "PASS: rustfmt, clippy, clippy lib-only, test, verify x7, hook fixtures, load-log fixtures, git-env isolation, gate fixtures, $tools_verdict, eol gate, root-documents gate, controls-pack self-test, ${pack_verdict:+$pack_verdict, }lint, money-scan, pack-sync, push guard, target directory, commit message, ${loader_verdict:+$loader_verdict, }${port_verdict:+$port_verdict, }probe self-test, probe runner cases, load budget"
    [ -n "$loader_verdict" ] || echo "UNCHECKED, not a pass: loader constants"
    [ -n "$port_verdict" ] || echo "UNCHECKED, not a pass: the Devin port against the skill, which is not on this machine"
    [ -n "$pack_verdict" ] || echo "UNCHECKED, not a pass: part of the controls pack (its stage names the languages)"
    exit 0
fi
echo "FAIL: ${failed[*]}"
exit 1
