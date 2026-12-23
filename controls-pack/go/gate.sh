#!/usr/bin/env bash
# The gate of a Go project [R:the-go-compiler-is-not-the-whole-checker]. Copy it with .golangci.yml, run it
# from the root of the module, and let the push and the CI job call this one file.
# 0: clean. 1: a finding. 2: a tool is missing, which is not a pass.
# RELEARN_OFFLINE=1 leaves out govulncheck, which needs the network, and says so.
set -uo pipefail
tools=(go golangci-lint relearnvet)
[[ "${RELEARN_OFFLINE:-}" == 1 ]] || tools+=(govulncheck)
for t in "${tools[@]}"; do
  command -v "$t" >/dev/null || { echo "UNCHECKED: missing $t" >&2; exit 2; }
done
bad=0
step() { echo "== $*"; "$@" || { echo "FAILED: $*"; bad=1; }; }
step go vet ./...
step golangci-lint run ./...
step go vet -vettool="$(command -v relearnvet)" ./...
step env CGO_ENABLED=1 go test -race -count=1 ./...
if [[ "${RELEARN_OFFLINE:-}" == 1 ]]; then
  echo "SKIPPED govulncheck: RELEARN_OFFLINE is set"
else
  step govulncheck ./...
fi
exit "$bad"
