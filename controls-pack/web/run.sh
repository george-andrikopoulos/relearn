#!/usr/bin/env bash
# Runs every case of this pack. 0 all as named / 1 a disagreement / 2 a tool is missing. No network.
set -u
cd "$(dirname "$0")" || exit 2
command -v node >/dev/null || { echo 'UNCHECKED: this tool is missing: node 24' >&2; exit 2; }
command -v npm >/dev/null || { echo 'UNCHECKED: this tool is missing: npm' >&2; exit 2; }
node -e 'process.exit(Number(process.versions.node.split(".")[0]) >= 24 ? 0 : 1)' || { echo 'UNCHECKED: this tool is missing: node 24, found an older one' >&2; exit 2; }
[ -d node_modules/eslint ] || { echo 'UNCHECKED: this tool is missing: the packages of package.json: npm ci --ignore-scripts' >&2; exit 2; }
node --test --test-reporter=dot eslint-plugin-relearn/relearn.test.js >/dev/null; rules=$?
if [ "$rules" -eq 0 ]; then echo 'ok   RuleTester: every rule of eslint-plugin-relearn'; else echo 'FAIL RuleTester: node --test eslint-plugin-relearn/relearn.test.js'; fi
node run.mjs; cases=$?
[ "$cases" -eq 2 ] && exit 2
[ "$rules" -eq 0 ] && exit "$cases"
exit 1
