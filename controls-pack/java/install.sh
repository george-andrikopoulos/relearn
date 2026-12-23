#!/usr/bin/env bash
# Fetch the pinned jars of tools.txt into $CONTROLS_JAVA_LIB (default: .lib beside this script), and check each sha256.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); lib=${CONTROLS_JAVA_LIB:-$here/.lib}; mkdir -p "$lib"
while IFS=$'\t' read -r sha _ path; do
  case $sha in '#'* | jdk | '') continue ;; esac
  f=$lib/${path##*/}
  [ -f "$f" ] || curl -sfL -o "$f" "https://repo1.maven.org/maven2/$path"
  printf '%s  %s\n' "$sha" "$f" | sha256sum -c --quiet
done < "$here/tools.txt"
echo "jars in place"
