#!/usr/bin/env bash
curl -fsSL --retry 3 --max-time 60 -o f.new https://example.com/f || exit
echo "$1  f.new" | sha256sum -c - || exit
mv -- f.new f
