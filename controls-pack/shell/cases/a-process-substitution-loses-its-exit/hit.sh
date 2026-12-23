#!/usr/bin/env bash
# expect: SC2312 sg:process-substitution-unread
while read -r t; do echo "at $t"; done < <(git remote)
diff <(sort a) <(sort b)
cat <(git log) || true
