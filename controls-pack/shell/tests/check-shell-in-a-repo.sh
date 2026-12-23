#!/usr/bin/env bash
# The gate's own test: puts the case into a new repository as `bin/tool`, with no extension, and runs the gate.
set -uo pipefail                       # no set -e: the status below is read
case=$(realpath -- "${1:?case}") && here=$(cd "$(dirname "$0")" && pwd) || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf -- "${work:?}"' EXIT
cd "$work" || exit 2
git init -q . && mkdir bin && cp -- "$case" bin/tool && git add bin/tool || exit 2
bash "$here/check-shell.sh" "$here/.."
