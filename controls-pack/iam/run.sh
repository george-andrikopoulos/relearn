#!/usr/bin/env bash
# Runs every case; see run.mjs. 0: all as named. 1: a disagreement. 2: UNCHECKED, a tool is missing.
set -uo pipefail                       # no set -e: the status is that of the one command
cd "$(dirname "$0")" || exit 2
command -v node >/dev/null || { echo "UNCHECKED node is missing" >&2; exit 2; }
exec node run.mjs
