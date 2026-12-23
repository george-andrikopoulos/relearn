#!/usr/bin/env bash
# expect: SC2030 SC2031
failed=0
cat list | while read -r f; do [ -s "$f" ] || failed=1; done
exit "$failed"
