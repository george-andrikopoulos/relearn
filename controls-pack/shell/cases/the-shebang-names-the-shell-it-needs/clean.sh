#!/usr/bin/env bash
set -o pipefail
f() { local a=1; if [[ $a = 1 ]]; then bash deploy.sh; fi; }
f
