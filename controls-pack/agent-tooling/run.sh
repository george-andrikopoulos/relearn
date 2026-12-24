#!/usr/bin/env bash
# Runs every case of this folder. 0 all as named / 1 a disagreement / 2 a tool is missing.
#   *.rs       //~ want: CODE     the file must be refused with this code and no other; a clean one builds and runs
#   *.json     "check", "says"    a server for blackbox/mcp_stdio.py; a hit must make that check say that text
#   *.sh       # says: TEXT       a script that must exit 1 and say the text; a clean one must exit 0
#   *.law.py   # want: TEST       a module with a mistake; that test of python/test_held.py must fail on it
#   others     # want: RULE       ast-grep, or ruff:CODE; a clean file names the rule that must be silent after `not:`
# It works on a copy in $CONTROLS_WORK (default: a folder under the temporary one, kept for the next run).
# RUST=0 leaves the types out: they are then UNCHECKED, and the exit is 2 and not 0.
set -u
cd "$(dirname "$0")" || exit 2
miss() { echo "UNCHECKED: $1 is missing"; exit 2; }
PYTHON=${PYTHON:-python3}; AST_GREP=${AST_GREP:-ast-grep}
command -v git >/dev/null || miss git
command -v "$PYTHON" >/dev/null || miss "$PYTHON (set PYTHON)"
"$PYTHON" -c 'import hypothesis, pytest' 2>/dev/null || miss "pytest or hypothesis"
"$PYTHON" -m ruff --version >/dev/null 2>&1 || miss ruff
[ "$("$AST_GREP" --version 2>/dev/null | awk '{ print $2 }')" = "$(awk '$1 == "ast-grep" { print $2 }' tools.txt)" ] || miss "ast-grep of tools.txt"
work=${CONTROLS_WORK:-${TMPDIR:-/tmp}/controls-pack-agent-tooling}; PACK=$work/copy; mkdir -p "$PACK" "$work/here" || exit 2
cp -Rp rust python blackbox ast-grep cases "$PACK/" && cd "$PACK" || exit 2
case $(uname -s) in MINGW* | MSYS*) PACK=$(cygpath -m "$PACK") ;; esac
export PACK PYTHON PYTHONDONTWRITEBYTECODE=1 CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/target} CARGO_NET_OFFLINE=true
fails=0; cases=0; unchecked=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
field() { sed -nE "s@^(//~|//|#) $1: *@@p" "$2" | tr -d '\r' | head -1; }

laws() { ( cd python && AGENT_RULES=$1 PYTHONPATH=$2 "$PYTHON" -m pytest -q -p no:cacheprovider -p no:randomly "${@:3}" test_held.py ) > "$work/laws.log" 2>&1; }
laws held . && ok "python: every law holds for python/held.py" || { bad "python laws"; tail -30 "$work/laws.log"; }

if [ "${RUST:-1}" = 1 ]; then
  for t in cargo clippy-driver; do command -v $t >/dev/null || miss "$t"; done
  ( cd rust && cargo clippy -j"${CARGO_BUILD_JOBS:-2}" --all-targets -- -D warnings && cargo test -j"${CARGO_BUILD_JOBS:-2}" ) > "$work/crate.log" 2>&1 \
    && ok "rust: clippy, laws, doc examples" || { bad rust; tail -30 "$work/crate.log"; }
  ( cd rust && cargo build -j"${CARGO_BUILD_JOBS:-2}" --message-format=json ) > "$work/build.json" 2>/dev/null || miss "a build of the types"
  externs=()
  for c in agent_types serde serde_json cap_std; do
    lib=$(grep -oE "\"[^\"]*lib$c(-[0-9a-f]+)?\.rlib\"" "$work/build.json" | tail -1 | tr -d '"' | sed 's@\\\\@/@g'); externs+=(--extern "$c=$lib")
  done
fi

rust_case() {
  want=$(field want "$1"); exe=$work/case.exe; rm -f "$exe"
  CLIPPY_CONF_DIR=$PACK/rust clippy-driver --edition 2024 --crate-name case "$1" -L "dependency=$CARGO_TARGET_DIR/debug/deps" "${externs[@]}" \
    -D clippy::disallowed_methods -D clippy::print_stdout -A dead_code --error-format=json --emit=link -o "$exe" > "$work/out" 2>&1; rc=$?
  codes=$(grep -oE '"code":\{"code":"[^"]+"' "$work/out" | cut -d'"' -f6 | sort -u | tr '\n' ' '); codes=${codes% }
  if [ -n "$want" ]; then
    if [ $rc -ne 0 ] && [ "$codes" = "$want" ]; then ok "$1: $want"; else bad "$1: wanted $want, got '$codes'"; fi
  elif [ $rc -eq 0 ] && [ -z "$codes" ] && ( cd rust && "$exe" ) > "$work/out" 2>&1; then ok "$1: silent"
  else bad "$1: '$codes'"; tail -5 "$work/out"; fi
}
named() { sed -nE "s/^  \"$1\": \"(.*)\",?\r?\$/\1/p" "$2" | sed 's/\\"/"/g'; }
box_case() {
  sed "s@\"python\"@\"$PYTHON\"@" "$1" > "${1%.json}.run"
  "$PYTHON" blackbox/mcp_stdio.py "${1%.json}.run" "$(named check "$1")" > "$work/out" 2>&1; rc=$?; says=$(named says "$1")
  case ${1##*/} in
  hit*) if [ $rc = 1 ] && [ -n "$says" ] && grep -qF -- "$says" "$work/out"; then ok "$1: $says"; else bad "$1: exit $rc, not '$says'"; cat "$work/out"; fi ;;
  *) if [ $rc = 0 ]; then ok "$1: held"; else bad "$1: exit $rc"; cat "$work/out"; fi ;;
  esac
}
script_case() {
  ( cd "$work/here" && bash "$PACK/$1" ) > "$work/out" 2>&1; rc=$?; says=$(field says "$1")
  case ${1##*/} in
  hit*) if [ $rc = 1 ] && [ -n "$says" ] && grep -qF -- "$says" "$work/out"; then ok "$1: $says"; else bad "$1: exit $rc, not '$says'"; cat "$work/out"; fi ;;
  *) if [ $rc = 0 ]; then ok "$1: held"; else bad "$1: exit $rc"; cat "$work/out"; fi ;;
  esac
}
law_case() {
  want=$(field want "$1"); cp "$1" "$work/here/wrong_rules.py"
  laws wrong_rules "$(cygpath -m "$work/here" 2>/dev/null || echo "$work/here")" -k "$want"; rc=$?
  if [ $rc = 1 ] && [ -n "$want" ] && grep -q "^FAILED .*::$want" "$work/laws.log"; then ok "$1: $want fails"; else bad "$1: exit $rc"; tail -20 "$work/laws.log"; fi
}
pattern_case() {
  want=$(field want "$1")$(field not "$1")
  case $want in
  ruff:*) out=$("$PYTHON" -m ruff check --config python/ruff.toml --no-cache --output-format concise "$1" 2>&1 | grep -oE " ${want#ruff:} " | tr -d " " | sort -u); want=${want#ruff:} ;;
  *) out=$("$AST_GREP" scan -c ast-grep/sgconfig.yml --json=stream "$1" 2> "$work/err" | grep -oE '"ruleId":"[^"]+"' | cut -d'"' -f4 | sed -E 's/-[a-z]+$//' | sort -u) ;;
  esac
  case ${1##*/} in
  hit*) if [ -n "$want" ] && [ "$out" = "$want" ]; then ok "$1: $want"; else bad "$1: wanted $want, got '$out'"; fi ;;
  *) if [ -n "$want" ] && [ -z "$out" ]; then ok "$1: silent"; else bad "$1: '$out' '$want'"; fi ;;
  esac
}
for f in cases/*/*; do
  case $f in
  *.run) rm -f "$f"; continue ;;
  *.rs) if [ "${RUST:-1}" = 1 ]; then rust_case "$f"; else echo "UNCHECKED $f: RUST=0"; unchecked=$((unchecked + 1)); fi ;;
  *.json) box_case "$f"; rm -f "${f%.json}.run" ;;
  *.sh) script_case "$f" ;;
  *.law.py) law_case "$f" ;;
  *) pattern_case "$f" ;;
  esac
  cases=$((cases + 1))
done
for tag in cases/*/; do
  ls "$tag" | grep -q '^hit' && ls "$tag" | grep -q '^clean' || bad "$tag has not both a hit and a clean case"
done
echo "$cases cases, $fails failed, $unchecked unchecked"
[ $fails -eq 0 ] || exit 1
[ $cases -gt 0 ] && [ $unchecked -eq 0 ] || exit 2
