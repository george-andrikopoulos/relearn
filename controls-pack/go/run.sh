#!/usr/bin/env bash
# Runs every case, in a temporary copy. 0: all as named. 1: a disagreement. 2: a tool is missing or has another version.
# -trimpath lets the build cache serve a copy at a new path.
# RELEARN_LINT names a golangci-lint that is not on the PATH. No network is used after `go mod download`.
set -uo pipefail
cd "$(dirname "$0")" || exit 2
missing() { echo "UNCHECKED: missing $1" >&2; exit 2; }
export GOTOOLCHAIN=local GOFLAGS="${GOFLAGS:--p=4} -trimpath" CGO_ENABLED=1
command -v go >/dev/null || missing "go 1.27.5"
[[ "$(go env GOVERSION)" == go1.27* ]] || missing "go 1.27.5, found $(go env GOVERSION)"
lint="${RELEARN_LINT:-$(command -v golangci-lint)}"
[[ -n "$lint" ]] || missing "golangci-lint 2.16.0"
version="$("$lint" version 2>&1)" || missing "golangci-lint 2.16.0: $lint does not run"
[[ "$version" =~ version\ v?2\.16\.0 ]] || missing "golangci-lint 2.16.0, found: $version"
cc="$(go env CC)"
command -v "${cc%% *}" >/dev/null || missing "a C compiler (${cc%% *}): go test -race needs cgo"
work="$(mktemp -d)" || exit 2
trap 'rm -rf "$work"' EXIT
exe="$(go env GOEXE)"
cp -r . "$work/pack" && cd "$work/pack" || exit 2
# go vet caches a finding with the folder it was made in, and this copy has a new one each time. A build ID of its own
# makes the tool a new one, so no finding comes from an earlier run.
(cd relearnvet && go build -ldflags "-buildid=$work" -o "$work/relearnvet$exe" .) || exit 2
go build -o "$work/runner$exe" ./runner || exit 2
(cd relearnvet && go test ./...) || { echo "FAIL relearnvet: its own test data disagrees"; exit 1; }
"$work/runner$exe" "$lint" "$work/relearnvet$exe"
