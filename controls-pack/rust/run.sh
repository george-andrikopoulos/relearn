#!/usr/bin/env bash
# Runs every case. hit must be reported for the reason and at the line that it names; clean must be silent.
#   0 all as named / 1 a disagreement / 2 a tool is missing or a step could not run
# Usage: run.sh [--fetch]     --fetch may use the network, to get the crates; without it the run is offline.
# WORK (default: a temporary folder, deleted at the end) is written to; name one that stays and the next run is fast;
# AST_GREP and JQ name the tools if they are not on PATH.
# MIRI_TOOLCHAIN names the nightly with miri, if it is installed under another name.
#
# In a case, `//~ code code` names what is reported on that line; `//^` on the line above; `//~?` may be absent (another system).
# File names: hit.WHAT.rs, clean.WHAT.rs, miss.WHAT.rs (a known gap: silent, and listed), WHAT being
#   lint, type     clippy with lints.toml and clippy.toml        unsafe   the same with the unsafe tables
#   sg             ast-grep                                      asm      gates/asm-has-no.sh
#   test, utest    a test: hit fails with the text in `//! fails:`        miri   the same under Miri
#                  (`//! miri: -Z..` gives it flags)
#   tree           a checkout: each-feature-builds-alone, unsafe-code-runs-under-miri, a-rust-file-holds-more-than-rust
set -u
here=$(cd "$(dirname "$0")" && pwd)
cd "$here" || exit 2
if [ -z "${WORK-}" ]; then
  WORK=$(mktemp -d) || exit 2
  trap 'rm -rf "${WORK:?}"' EXIT
fi
AST_GREP=${AST_GREP:-ast-grep}
JQ=${JQ:-jq}
export CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2} RUSTFLAGS='' CARGO_TARGET_DIR="$WORK/build"
version() { awk -F'\t' -v n="$1" '$1 == n { print $2 }' tools.txt; }
stable=$(version rust) nightly=${MIRI_TOOLCHAIN:-$(version rust-nightly)}
net=--offline lock=--locked
if [ "${1-}" = --fetch ]; then net='' lock=''; fi

missing=0
need() { "${@:2}" >/dev/null 2>&1 || { echo "UNCHECKED: no $1, see tools.txt" >&2; missing=1; }; }
need jq "$JQ" --version
need "rust $stable" cargo "+$stable" clippy -V
need "rust $nightly with miri" cargo "+$nightly" miri --version
need cargo-hack cargo "+$stable" hack --version
need ast-grep "$AST_GREP" --version
[ $missing = 0 ] || exit 2
[ "$("$AST_GREP" --version | awk '{ print $2 }')" = "$(version ast-grep)" ] || { echo "UNCHECKED: ast-grep is not $(version ast-grep)" >&2; exit 2; }

results=$WORK/results.tsv
mkdir -p "$WORK" && : >"$results" || exit 2
say() { printf '%s\t%s\t%s\t%s\n' "$@" >>"$results"; } # tag, file, OK | DISAGREE | MISS, detail
die() { echo "UNCHECKED: could not run: $1" >&2; tail -40 "$WORK/$2" >&2; exit 2; }
tag_of() { basename "$(dirname "$1")"; }

# ---- the two workspaces -------------------------------------------------------------------------------------------
workspace() { # name, library, lint table, clippy.toml, kinds of examples, kinds of tests
  local ws=$WORK/$1 lib=$2 n=0 f kind
  rm -rf "${ws:?}/${lib:?}" "${ws:?}/cases"
  mkdir -p "$ws/cases"
  cp -Rp "$lib" "$ws/$lib"
  cp -Rp cases "$ws/cases/cases"
  cp "$4" "$ws/clippy.toml"
  {
    printf '[workspace]\nresolver = "3"\nmembers = ["%s", "cases"]\n\n' "$lib"
    sed 's/^\[lints\./[workspace.lints./' "$3"
  } >"$ws/Cargo.toml"
  {
    printf '[package]\nname = "cases"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n[lib]\npath = "lib.rs"\n[lints]\nworkspace = true\n[dependencies]\n'
    cat "harness/$1-deps.toml"
    for kind in $5; do for f in cases/*/*."$kind".rs; do n=$((n + 1)); printf '[[example]]\nname = "c%s"\ncrate-type = ["lib"]\npath = "%s"\n' $n "$f"; done; done
    for kind in $6; do for f in cases/*/*."$kind".rs; do n=$((n + 1)); printf '[[test]]\nname = "%s%s"\npath = "%s"\n' "$kind" $n "$f"; done; done
  } >"$ws/cases/Cargo.toml"
  # names every dependency, so that clippy can resolve the paths in clippy.toml
  awk '/^\[target.*linux/ { on = "#[cfg(target_os = \"linux\")] " } /^[a-z-]+ = / { gsub("-", "_", $1); print on "use " $1 " as _;" }' "harness/$1-deps.toml" >"$ws/cases/lib.rs"
  if [ -f "harness/$1.lock" ]; then cp "harness/$1.lock" "$ws/Cargo.lock"; fi
}
workspace safe lib lints.toml clippy.toml 'lint type' test
workspace unsafe lib-ffi lints-unsafe.toml clippy-unsafe.toml unsafe 'utest miri'

none() { grep . || :; } # an empty line is no line
expected() {
  awk '
    { i = index($0, "//~"); up = 0; if (!i) { i = index($0, "//^"); up = 1 } }
    i && substr($0, i + 3, 1) != "?" { n = split(substr($0, i + 3), w, " "); for (k = 1; k <= n; k++) print NR - up, w[k] }
  ' "$1" | sort -u
}
optional() { awk '{ i = index($0, "//~?") } i { n = split(substr($0, i + 4), w, " "); for (k = 1; k <= n; k++) print NR, w[k] }' "$1" | sort -u; }
compare() { # case, file of "path line code"
  local got want
  got=$(awk -v f="$1" '$1 == f { print $2, $3 }' "$2" | sort -u)
  got=$(comm -23 <(printf '%s\n' "$got") <(optional "$1"))
  want=$(expected "$1")
  case $(basename "$1") in
    hit*) if [ -n "$want" ] && [ "$got" = "$want" ]; then say "$(tag_of "$1")" "$1" OK "$(tr '\n' ';' <<<"$want")"; return; fi ;;
    clean*) if [ -z "$got" ]; then say "$(tag_of "$1")" "$1" OK silent; return; fi ;;
    miss*) if [ -z "$got" ]; then say "$(tag_of "$1")" "$1" MISS silent; return; fi ;;
  esac
  say "$(tag_of "$1")" "$1" DISAGREE "$(diff <(none <<<"$want") <(none <<<"$got") | grep '^[<>]' | sed 's/^</not reported:/; s/^>/not expected:/' | tr '\n' ';')"
}

# ---- lints and types ----------------------------------------------------------------------------------------------
found=$WORK/found.txt
: >"$found"
for ws in safe unsafe; do
  library=held; [ $ws = unsafe ] && library=held-ffi
  (cd "$WORK/$ws" && cargo "+$stable" clippy -q $net $lock -p $library -- -D warnings) >"$WORK/lib-$ws.log" 2>&1 || die "the library $library does not pass its own lints" "lib-$ws.log"
  # allow-invalid hides a misspelt path, and such a ban does nothing. Here every path must be a function, or be known
  # to exist on another system only (harness/not-everywhere.txt).
  sed -i 's/, allow-invalid = true//' "$WORK/$ws/clippy.toml"
  (cd "$WORK/$ws" && cargo "+$stable" clippy $net $lock -p cases --lib) >"$WORK/paths-$ws.log" 2>&1 || die "the paths in clippy.toml" "paths-$ws.log"
  while read -r path; do say clippy.toml "$path" DISAGREE "this path is no function, so the ban does nothing"; done < <(
    sed -n 's/^warning: `\(.*\)` does not refer to .*/\1/p' "$WORK/paths-$ws.log" | sort -u | comm -23 - harness/not-everywhere.txt)
  # The exit code says nothing here: the hits make it fail. That it ran is shown by the number of cases it reports on.
  (cd "$WORK/$ws" && cargo "+$stable" clippy -q $net $lock -p cases --examples --keep-going --message-format=json -- -A dead_code) >"$WORK/$ws.json" 2>"$WORK/$ws.log"
  "$JQ" -r -f harness/messages.jq "$WORK/$ws.json" | tr -d '\r' >>"$found" || die jq "$ws.log"
  seen=$("$JQ" -r 'select(.target.kind? // [] | index("example")) | .target.src_path' "$WORK/$ws.json" | sort -u | wc -l)
  want=$(grep -c '^\[\[example' "$WORK/$ws/cases/Cargo.toml")
  [ "$seen" -eq "$want" ] || die "clippy looked at $seen of $want cases in $ws" "$ws.log"
done
for f in cases/*/*.lint.rs cases/*/*.type.rs cases/*/*.unsafe.rs; do compare "$f" "$found"; done

# ---- ast-grep: each sg case, and silence on every other clean case and on the libraries ---------------------------
"$AST_GREP" scan -c sgconfig.yml --json=stream cases lib lib-ffi 2>"$WORK/sg.log" |
  "$JQ" -r -f harness/scan.jq | tr -d '\r' >"$WORK/sg.txt" || die jq sg.log
[ -s "$WORK/sg.txt" ] || die "ast-grep found nothing at all" sg.log
for f in cases/*/*.sg.rs; do compare "$f" "$WORK/sg.txt"; done
grep -E '^(lib|cases/[^ ]*/clean[^ /]*\.(lint|type|unsafe)\.rs)' "$WORK/sg.txt" | while read -r file line rule; do
  say "$(tag_of "$file")" "$file" DISAGREE "ast-grep on correct code: line $line $rule"
done

# ---- tests --------------------------------------------------------------------------------------------------------
judge() { # case, exit code, log
  local text
  text=$(sed -n 's,^//! fails: ,,p' "$1")
  case $(basename "$1") in
    hit*) if [ -n "$text" ] && [ "$2" != 0 ] && grep -qF -- "$text" "$3"; then say "$(tag_of "$1")" "$1" OK "fails: $text"; else say "$(tag_of "$1")" "$1" DISAGREE "exit $2, without: $text"; fi ;;
    *) if [ "$2" = 0 ] && grep -q '^test result: ok. [1-9]' "$3"; then say "$(tag_of "$1")" "$1" OK passes; else say "$(tag_of "$1")" "$1" DISAGREE "exit $2: $(grep -m1 -A1 -E 'panicked|error' "$3" | tr '\n' ' ')"; fi ;;
  esac
}
for ws in safe unsafe; do
  kind=test; [ $ws = unsafe ] && kind=utest
  (cd "$WORK/$ws" && RUSTFLAGS='--cap-lints allow' cargo "+$stable" test -q $net $lock -p cases --test "$kind*" --no-run --message-format=json) >"$WORK/$ws-tests.json" 2>"$WORK/$ws-tests.log" ||
    { "$JQ" -r 'select(.reason == "compiler-message") | .message.rendered' "$WORK/$ws-tests.json" >>"$WORK/$ws-tests.log"; die "the tests in $ws do not build" "$ws-tests.log"; }
  while IFS=$'\t' read -r src exe; do
    timeout 60 "$exe" >"$WORK/one.log" 2>&1 </dev/null
    rc=$?
    judge "$(sed 's,^.*cases/cases/,cases/,' <<<"$src")" $rc "$WORK/one.log"
  done < <("$JQ" -r 'select(.executable and .profile.test) | [.target.src_path, .executable] | map(gsub("\\\\"; "/")) | @tsv' "$WORK/$ws-tests.json" | tr -d '\r')
done
while read -r name path; do
  (cd "$WORK/unsafe" && MIRIFLAGS=$(sed -n 's,^//! miri: ,,p' "$here/$path") CARGO_TARGET_DIR="$WORK/build-miri" cargo "+$nightly" miri test -q $net $lock -p cases --test "$name") >"$WORK/one.log" 2>&1 </dev/null
  judge "$path" $? "$WORK/one.log"
done < <(awk -F'"' '/^name = "miri/ { n = $2 } n && /^path/ { print n, $2; n = "" }' "$WORK/unsafe/cases/Cargo.toml")

# ---- emitted code, and checkouts ----------------------------------------------------------------------------------
gate() { # case, exit code, detail: the gate says 1 for hit and 0 for clean
  local want=0
  case $(basename "$1") in hit*) want=1 ;; esac
  if [ "$2" = $want ]; then say "$(tag_of "$1")" "$1" OK "$3"; else say "$(tag_of "$1")" "$1" DISAGREE "exit $2: $3"; fi
}
for f in cases/*/*.asm.rs; do
  rustc "+$stable" -C opt-level=3 --edition 2024 --crate-type lib --crate-name one --emit asm -o "$WORK/one.s" "$f" >"$WORK/one.log" 2>&1 || die rustc one.log
  out=$(bash gates/asm-has-no.sh "$WORK/one.s" claimed $(sed -n 's,^//! no: ,,p' "$f"))
  gate "$f" $? "${out:-none there}"
done
for t in cases/unsafe-code-runs-under-miri/*.tree; do
  out=$(bash gates/unsafe-needs-miri.sh "$t")
  gate "$t" $? "$(grep -c 'R:' <<<"$out") crates without a step"
done
for t in cases/a-rust-file-holds-more-than-rust/*.tree; do
  out=$(bash gates/subjects-are-named.sh "$t")
  gate "$t" $? "$(grep -c 'R:' <<<"$out") subjects that CLAUDE.md does not name"
done
for t in cases/each-feature-builds-alone/*.tree; do
  tree=$WORK/tree-$(basename "$t")
  mkdir -p "$tree" && cp -R "$t/." "$tree/" || die cp one.log
  (cd "$tree" && cargo "+$stable" check -q --offline --workspace) >"$WORK/one.log" 2>&1 || die "the whole workspace must build: $t" one.log
  (cd "$tree" && cargo "+$stable" hack check --offline --workspace --each-feature --no-dev-deps --keep-going) >"$WORK/one.log" 2>&1
  rc=$?
  if [ $rc != 0 ] && grep -q 'error\[E0425\]' "$WORK/one.log"; then rc=1; elif [ $rc != 0 ]; then rc=9; fi
  gate "$t" $rc "cargo hack, while cargo check --workspace passes"
done

# ---- the table and the cases name the same rules ------------------------------------------------------------------
[ -f controls.tsv ] || { echo "no controls.tsv" >&2; exit 2; }
tail -n +2 controls.tsv | cut -f1 | sort -u >"$WORK/tags"
for d in cases/*/; do basename "$d"; done | sort >"$WORK/case-tags"
while read -r tag; do say "$tag" controls.tsv DISAGREE "in only one of controls.tsv and cases/"; done < <(comm -3 "$WORK/tags" "$WORK/case-tags" | tr -d '\t')
while read -r tag; do
  ls cases/"$tag"/hit* >/dev/null 2>&1 && ls cases/"$tag"/clean* >/dev/null 2>&1 || say "$tag" controls.tsv DISAGREE "no hit or no clean case"
done <"$WORK/case-tags"

# every lint, ban and pattern that the table names is reported by a hit case of that rule
while IFS=$'\t' read -r tag _ id _; do
  case $id in
    clippy::* | rustc::*) name=${id%%\[*} name=${name#rustc::} ;;
    ast-grep\[*) name=${id#ast-grep?} name=${name%]} ;;
    *) continue ;;
  esac
  cat cases/"$tag"/hit*.rs 2>/dev/null | grep -qE "//[~^][^/]*[ ^~]$name( |\$)" || say "$tag" controls.tsv DISAGREE "no hit case names $id"
done < <(tail -n +2 controls.tsv)

if [ "${1-}" = --fetch ]; then cp "$WORK/safe/Cargo.lock" harness/safe.lock; cp "$WORK/unsafe/Cargo.lock" harness/unsafe.lock; fi
files=$(find cases -mindepth 2 -maxdepth 2 | wc -l) judged=$(cut -f2 "$results" | grep '^cases' | sort -u | wc -l)
[ "$files" -eq "$judged" ] || { echo "judged $judged of $files cases" >&2; exit 2; }
awk -F'\t' '{ n[$1]++; if ($3 == "DISAGREE") bad[$1]++; if ($3 == "MISS") miss[$1]++ }
  END { for (t in n) printf "%s\t%s\t%d checks%s\n", (bad[t] ? "DISAGREE" : "ok"), t, n[t], (miss[t] ? ", " miss[t] " a known gap" : "") }' "$results" | sort -k2
grep DISAGREE "$results"
bad=$(grep -c DISAGREE "$results")
echo "$(cut -f1 "$results" | sort -u | wc -l) rules, $judged cases, $bad disagreements"
[ "$bad" -eq 0 ]
