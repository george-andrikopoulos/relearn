#!/usr/bin/env bash
# Every case of this pack, then the tests of lib/. 0 all as named / 1 a disagreement / 2 a tool is missing. Offline.
# PYTHON: a Python 3.12 or later with the packages of tools.txt.
set -u
cd "$(dirname "$0")" || exit 2
export PYTHONDONTWRITEBYTECODE=1 HYPOTHESIS_STORAGE_DIRECTORY="${TMPDIR:-/tmp}/hypothesis"
"${PYTHON:=python3}" -c "" 2>/dev/null || { echo "UNCHECKED: $PYTHON does not run" >&2; exit 2; }
"$PYTHON" check_cases.py
cases=$?
[ "$cases" -le 1 ] || exit 2
"$PYTHON" -m pytest -q -p no:cacheprovider lib/test_lib.py
tests=$?
[ "$tests" -le 1 ] || exit 2
exit $((cases | tests))
