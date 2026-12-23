#!/usr/bin/env bash
# R:unsafe-code-runs-under-miri. Every crate with unsafe code has a `cargo miri test` in a CI file or a script.
# Usage: unsafe-needs-miri.sh [ROOT]    0 clean / 1 a crate without the step / 2 no crate found
# A step names the crate with -p, or names no crate and so runs the whole workspace.
set -u
root=${1:-.}
steps=$(find "$root" \( -name target -o -name node_modules -o -name .git \) -prune -o -type f \
  \( -path '*/.github/workflows/*' -o -name '.gitlab-ci.yml' -o -name '*.sh' -o -iname justfile -o -name Makefile -o -name Makefile.toml \) \
  -exec grep -hE '^[^#]*cargo[^#]* miri (nextest run|test)' {} + 2>/dev/null)
found=0 bad=0
while IFS= read -r manifest; do
  dir=$(dirname "$manifest")
  name=$(sed -n '/^\[package\]/,/^\[[^p]/s/^name *= *"\([^"]*\)".*/\1/p' "$manifest" | head -1)
  [ -n "$name" ] || continue
  found=$((found + 1))
  [ -d "$dir/src" ] || continue
  grep -rqE --include='*.rs' '^[^/]*\bunsafe +(\{|fn |impl[ <]|extern )' "$dir/src" || continue
  if ! grep -qE -- "(-p|--package)[ =]$name( |\$)" <<<"$steps" && ! grep -vE -- '(-p|--package)[ =]' <<<"$steps" | grep -q miri; then
    echo "$manifest: R:unsafe-code-runs-under-miri - $name has unsafe code and no step runs it under Miri"
    bad=1
  fi
done < <(find "$root" \( -name target -o -name .git \) -prune -o -type f -name Cargo.toml -print | sort)
[ "$found" -gt 0 ] || { echo "no crate under $root" >&2; exit 2; }
exit $bad
