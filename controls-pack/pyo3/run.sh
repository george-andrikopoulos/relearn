#!/usr/bin/env bash
# Every case of this pack. 0 all as named / 1 a disagreement / 2 UNCHECKED, a tool is missing.
# Offline once `cargo fetch --locked` ran in binding-lint, cases and demo. Builds in CARGO_TARGET_DIR, or in a
# temporary folder that it removes; the first makes the next run faster.
# PYTHON: a Python 3.12 or later with the packages of tools.txt.
set -u
cd "$(dirname "$0")" || exit 2
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}" RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.100.1}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
"${PYTHON:=python3}" -c "" 2>/dev/null || { echo "UNCHECKED: $PYTHON does not run" >&2; exit 2; }
command -v cargo >/dev/null || { echo "UNCHECKED: no cargo" >&2; exit 2; }
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
  made=$(mktemp -d) || exit 2
  trap 'rm -rf -- "${made:?}"' EXIT
  export CARGO_TARGET_DIR="$made"
fi
"$PYTHON" check_cases.py
