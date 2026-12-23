#!/usr/bin/env bash
# Runs every case; see run.py. 0: all as named. 1: a disagreement. 2: a tool is missing.
set -uo pipefail                       # no set -e: the status is that of the one command
cd "$(dirname "$0")" || exit 2
command -v "${PYTHON:-python3}" >/dev/null || { echo "UNCHECKED python3 is missing" >&2; exit 2; }
exec "${PYTHON:-python3}" -B run.py
