#!/usr/bin/env bash
grep -E "a+" f
date -u +%Y
sed -i.bak "s/a/b/" f && rm f.bak
