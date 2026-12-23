#!/usr/bin/env bash
# expect: sg:early-reader-under-pipefail
set -o pipefail
if git log | grep -q fix; then echo yes; fi
git log | head -n 1
