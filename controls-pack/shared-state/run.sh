#!/usr/bin/env bash
# Runs every case of this folder. 0 all as named / 1 a disagreement / 2 a tool is missing.
#   //~ want: CODE     the file must be refused, with this code and no other error
#   //~ run: TEXT      the program must fail, and say TEXT
#   //~ conf: DIR      use rust/DIR/clippy.toml
#   a clean file must pass the same lints without a word, and run to the end
# It works on a copy in $CONTROLS_WORK (default: a folder under the temporary one, kept for the next run).
# A *.law.py case names in `# want:` the test of python/test_disclosure.py that must fail on it; a clean one keeps all.
# JS=0, GO=0 or PY=0 leaves that language out: it is then UNCHECKED, and the exit is 2 and not 0.
set -u
cd "$(dirname "$0")" || exit 2
src=$PWD; fails=0; cases=0; unchecked=0
miss() { echo "UNCHECKED: $1 is missing"; exit 2; }
left_out() { echo "UNCHECKED $1"; unchecked=$((unchecked + 1)); }
for t in cargo clippy-driver rustc; do command -v $t >/dev/null || miss "$t"; done
work=${CONTROLS_WORK:-${TMPDIR:-/tmp}/controls-pack-shared-state}; here=$work/copy; mkdir -p "$here" || exit 2
cp -Rp rust go python stub cases ast-grep sgconfig.yml "$here/" && cd "$here" || exit 2
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/target} CARGO_NET_OFFLINE=true
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

( cd rust && cargo clippy -j"${CARGO_BUILD_JOBS:-2}" --all-targets -- -D warnings && cargo test -j"${CARGO_BUILD_JOBS:-2}" ) > "$work/crate.log" 2>&1 \
  && echo "ok   crate: clippy, laws, doc examples" || { bad "crate"; tail -30 "$work/crate.log"; }
( cd rust && RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=$CARGO_TARGET_DIR/loom cargo test -j"${CARGO_BUILD_JOBS:-2}" --release --test loom ) > "$work/loom.log" 2>&1 \
  && echo "ok   loom: every interleaving" || { bad loom; tail -30 "$work/loom.log"; }

lib=$work/lib; mkdir -p "$lib"
( cd rust && rustc --edition 2024 --crate-type rlib --crate-name house_types --out-dir "$lib" src/lib.rs --cap-lints allow ) || miss "the types do not build"
for s in stub/*.rs; do
  rustc --edition 2024 --crate-type rlib --crate-name "$(basename "$s" .rs)" --out-dir "$lib" "$s" --cap-lints allow || miss "$s does not build"
done
lints=(-D clippy::disallowed_methods -D clippy::disallowed_types -D clippy::arithmetic_side_effects
  -D clippy::struct_excessive_bools -D clippy::fn_params_excessive_bools)
field() { sed -n "s|^//~ $1: *||p" "$2" | tr -d '\r'; }
for f in cases/*/*.rs; do
  case $f in *.sg-*) continue ;; esac
  cases=$((cases + 1)); want=$(field want "$f"); says=$(field run "$f"); conf=$(field conf "$f")
  stub=$(field stub "$f"); ext=(); [ -n "$stub" ] && ext=(--extern "$stub=$lib/lib$stub.rlib")
  base=$(basename "$f"); exe=$work/case.exe; rm -f "$exe"
  case $base in hit*) [ -n "$want$says" ] || { bad "$f names no reason"; continue; } ;; esac
  CLIPPY_CONF_DIR=$here/rust${conf:+/$conf} clippy-driver --edition 2024 --crate-name case "$f" -L "$lib" \
    --extern "house_types=$lib/libhouse_types.rlib" "${ext[@]}" "${lints[@]}" -A dead_code \
    --error-format=json --emit=link -o "$exe" > "$work/out" 2>&1; rc=$?
  codes=$(grep -oE '"code":\{"code":"[^"]+"' "$work/out" | cut -d'"' -f6 | sort -u | tr '\n' ' '); codes=${codes% }
  if [ -n "$want" ]; then
    if [ $rc -ne 0 ] && [ "$codes" = "$want" ]; then echo "ok   $f: $want"; else bad "$f: wanted $want, got '$codes' (exit $rc)"; fi
    continue
  fi
  if [ $rc -ne 0 ] || [ -n "$codes" ]; then bad "$f: does not build clean: $codes"; cat "$work/out"; continue; fi
  "$exe" > "$work/out" 2>&1; rc=$?
  if [ -n "$says" ]; then
    if [ $rc -ne 0 ] && grep -qF -- "$says" "$work/out"; then echo "ok   $f: fails and says '$says'"; else bad "$f: exit $rc, not '$says'"; fi
  elif [ $rc -eq 0 ]; then echo "ok   $f: silent"; else bad "$f: exit $rc"; cat "$work/out"; fi
done
ag=${AST_GREP:-ast-grep}   # hit.sg-ID.EXT: ast-grep must report ID and nothing else; clean.sg-ID.EXT: nothing
"$ag" --version >/dev/null 2>&1 || miss "ast-grep (AST_GREP)"
for f in cases/*/*.sg-*; do
  cases=$((cases + 1)); id=${f##*.sg-}; id=${id%%.*}; id=${id%[0-9]}
  "$ag" scan -c sgconfig.yml --json=stream "$f" > "$work/sg" 2>"$work/sg.err"; rc=$?
  [ $rc -le 1 ] && ! grep -q 'Cannot parse' "$work/sg.err" || { bad "$f: ast-grep: $(head -3 "$work/sg.err")"; continue; }
  got=$(grep -oE '"ruleId":"[^"]+"' "$work/sg" | cut -d'"' -f4 | sort -u | tr '\n' ' '); got=${got% }
  case ${f##*/} in hit*) want=$id ;; *) want= ;; esac
  if [ "$got" = "$want" ]; then echo "ok   $f: ${got:-silent}"; else bad "$f: wanted '$want', got '$got'"; fi
done
for tag in cases/*/; do
  ls "$tag" | grep -q '^hit' && ls "$tag" | grep -q '^clean' || bad "$tag has not both a hit and a clean case"
done

if [ "${GO:-1}" = 1 ]; then
  command -v go >/dev/null || miss go
  ( cd go && go vet ./... && go test ./... ) > "$work/go.log" 2>&1 && echo "ok   go: laws" || { bad go; tail -30 "$work/go.log"; }
else left_out "go: GO=0"; fi
if [ "${JS:-1}" = 1 ]; then
  command -v node >/dev/null || miss node
  [ -d "$src/js/node_modules" ] || miss "js/node_modules (npm ci in js/)"
  ( cd "$src/js" && node check.mjs ) > "$work/js.log" 2>&1 && echo "ok   js: $(tail -1 "$work/js.log")" || { bad js; tail -30 "$work/js.log"; }
else left_out "js: JS=0"; fi
if [ "${PY:-1}" = 1 ]; then
  PYTHON=${PYTHON:-python3}; "$PYTHON" -c 'import hypothesis, pytest' 2>/dev/null || miss "pytest or hypothesis (set PYTHON)"
  mkdir -p "$work/law"; at=$(cygpath -m "$work/law" 2>/dev/null || echo "$work/law")
  for f in cases/*/*.law.py; do
    cp "$f" "$work/law/case_law.py"; want=$(sed -n 's/^# want: *//p' "$f" | tr -d '\r')
    ( cd python && DISCLOSURE=case_law PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=$at "$PYTHON" -m pytest -q -p no:cacheprovider ${want:+-k "$want"} test_disclosure.py ) > "$work/py.log" 2>&1; rc=$?
    if [ -z "$want" ] && [ $rc = 0 ]; then echo "ok   $f: every law"
    elif [ -n "$want" ] && [ $rc = 1 ] && grep -q "^FAILED .*::$want" "$work/py.log"; then echo "ok   $f: $want fails"
    else bad "$f: exit $rc"; tail -20 "$work/py.log"; fi
  done
else left_out "python: PY=0"; fi
echo "$cases cases, $fails failed, $unchecked unchecked"
[ $fails -eq 0 ] || exit 1
[ $cases -gt 0 ] && [ $unchecked -eq 0 ] || exit 2
