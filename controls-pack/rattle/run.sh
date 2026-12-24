#!/bin/bash
# run.sh   Every case of the Rattle pack. 0 all as named / 1 a disagreement / 2 a tool is missing
#   RATTLE   the folder rattle/ in a checkout of anthropics/rattle at the commit in tools.txt, with its build/rattle     BAZEL   bazel of the version it names
#   RATTLE_BAZELRC   optional: options of this machine, such as an output base and a repository cache
#   ./setup.sh fetches it and warms it:  RATTLE_DIR=... RATTLE_COMPILER=... ./setup.sh; . "$RATTLE_DIR/env"; ./run.sh
# The first run checks the logic and the library, which takes long; later ones a few minutes. The cases themselves fetch nothing.
set -u; export LC_ALL=C.UTF-8 PYTHONDONTWRITEBYTECODE=1; cd "$(dirname "$0")" && P=$PWD
export BAZEL=${BAZEL:-bazel} BAZEL_FLAGS=${BAZEL_FLAGS:---jobs=2}
for t in python3 git "$BAZEL"; do command -v "$t" >/dev/null || { echo "UNCHECKED: missing $t" >&2; exit 2; }; done
C=$(sed -n 's/^rattle\t\([0-9a-f]*\).*/\1/p' tools.txt)
[ "$(git -C "${RATTLE:-/nonexistent}" rev-parse HEAD 2>/dev/null)" = "$C" ] || { echo "UNCHECKED: missing RATTLE at commit $C" >&2; exit 2; }
W=$(mktemp -d) || exit 2; trap 'r=$?; rm -rf "${W:?}"; [ $r != 2 ] || echo "UNCHECKED: the run stopped before the last case" >&2; exit $r' EXIT; WS=$W/ws; ok=0; bad=0
say() {
	if [ $1 = 0 ]; then ok=$((ok+1)); echo "ok    $2 [$3]"
	else bad=$((bad+1)); echo "WRONG $2 [$3]"; head -12 $W/hit | sed 's/^/      hit:   /'; head -8 $W/clean | sed 's/^/      clean: /'; fi
}
# judge TAG CONTROL EVIDENCE: the status of the two sides is in H and K, their output in $W/hit and $W/clean
judge() { [ $H = 1 ] && [ $K = 0 ] && grep -qE -- "$3" $W/hit; say $? "$1" "$2"; }

# ---- what the text shows
s() { echo cases/$T/$1; }
gate() { # CHECK EVIDENCE HIT CLEAN [LIST]
	python3 rattle_gate.py $1 ${5-} "$3" >$W/hit 2>&1; H=$?; python3 rattle_gate.py $1 ${5-} "$4" >$W/clean 2>&1; K=$?; judge $T "rattle_gate.py $1" "$2"
}
T=a-clause-is-antt-not-rust; gate clauses 'lib.rt:3: clauses: `a - b`: where `a < b` it is 0' $(s hit_silent/src/lib.rt) $(s clean_silent/src/lib.rt)
T=a-name-in-a-clause-pattern-binds; gate patterns 'lib.rt:5: patterns: `LIMIT` in a pattern' $(s hit/src/lib.rt) $(s clean/src/lib.rt)
T=proved-safe-is-not-proved-correct; gate silent 'silent: `larger` is proved safe' $(s hit/src/lib.rt) $(s clean/src/lib.rt)
T=a-rattle-panic-runs-no-destructor; gate roots 'roots: the crate root does not say' $(s hit_root/src/lib.rt) $(s clean/src/lib.rt)
T=a-value-is-linear-until-it-is-drop; gate obligations 'obligations: `Ticket` is an obligation' $(s hit_derived/src/lib.rt) $(s clean/src/lib.rt) $(s obligations.txt)
T=only-a-program-build-gives-a-verdict; gate build 'build: `proved`: a green build of this proves nothing' $(s hit/BUILD.bazel) $(s clean/BUILD.bazel)
T=the-rust-dialect-is-not-rust; gate build 'build: a `.rs` root without `crate_edition`' $(s hit/BUILD.bazel) $(s clean/BUILD.bazel)
T=rattle-is-a-research-preview; gate pin 'pin: no full 40-digit commit' $(s hit/MODULE.bazel) $(s clean/MODULE.bazel)
gate pin 'pin: not anthropics/rattle' $(s hit_fork/MODULE.bazel) $(s clean/MODULE.bazel)

T=a-proof-never-weakens-the-claim; n=0
G() { git -c user.name=case -c user.email=case@example.invalid -c core.autocrlf=false "$@"; }
weaken() { # CASE: before/ is committed, the case is laid over it, and the gate compares
	local g; g=$(mktemp -d "$W/gXXXX"); cp -r cases/$T/before/. $g; (cd $g && G init -q && G add -A && G commit -qm before) || exit 2
	cp -r cases/$T/$1/. $g/; (cd $g && python3 "$P/rattle_gate.py" weaken HEAD)
}
weaken clean >$W/clean 2>&1; K=$?
while IFS=$'\t' read -r k want; do n=$((n+1)); weaken $k >$W/hit 2>&1; H=$?; judge $T "rattle_gate.py weaken, $k" "$want"; done <cases/$T/evidence.tsv
[ $n = 6 ] || { echo "UNCHECKED: the cases of $T were not read" >&2; exit 2; }

# ---- what the prover says
mkdir "$WS"; cp workspace.bazelrc "$WS/.bazelrc"; [ -z "${RATTLE_BAZELRC-}" ] || cat "$RATTLE_BAZELRC" >>"$WS/.bazelrc"
cp "$RATTLE/.bazelversion" "$WS/" 2>/dev/null; printf 'bazel-*\n' >"$WS/.gitignore"
{ printf 'module(name = "cases")\nbazel_dep(name = "rattle")\nlocal_path_override(module_name = "rattle", path = "%s")\n' "$RATTLE"
  sed -n '/^bazel_dep(name = "rules_rust"/p; /^rust = use_extension/,/^)/p' "$RATTLE/MODULE.bazel"
  printf 'use_repo(rust, "rust_toolchains")\nregister_toolchains("@rust_toolchains//:all")\n'; } >"$WS/MODULE.bazel"
for b in cases/*/*/BUILD.bazel; do
	d=${b%/BUILD.bazel}; to=$WS/${d#cases/}; mkdir -p "$(dirname "$to")"; cp -r $d "$to"; mkdir -p "$to/proofs"
	[ -e "$to/proofs/Lib.antt" ] || echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$to/proofs/Lib.antt"
done
cd "$WS" || exit 2; T=the-rust-dialect-is-not-rust; targets="//$T/hit:rustc //$T/clean:rustc"
for b in */*/BUILD.bazel; do d=${b%/BUILD.bazel}; targets="$targets //$d:${d##*/}"; done
python3 "$P/rattle_build.py" $W/log $targets >$W/got || { tail -30 $W/log; cat $W/got; echo "UNCHECKED: Bazel gave no answer for some case" >&2; exit 2; }
sed -i 's/\x1b\[[0-9;]*[A-Za-z]//g; s/\r$//' $W/log
prover() { # TAG CONTROL EVIDENCE [HIT] [CLEAN]
	local h=${4:-hit} c=${5:-clean}
	grep -qx "R //$1/$h:$h" $W/got; H=$((1-$?)); grep -qx "P //$1/$c:$c" $W/got; K=$?
	{ grep -B2 -A14 -F -- "--> $1/$h/" $W/log; grep -E '^error: the program takes the contract' $W/log; } >$W/hit
	grep -B2 -A8 -F -- "--> $1/$c/" $W/log >$W/clean; judge $1 "$2" "$3"
}
prover a-clause-is-antt-not-rust "the prover" 'expected type `ℕ`, but this has type `ℤ`'
prover a-fact-crosses-a-call-only-if-stated "the prover" 'result ≡ 2.* where result = two.result'
prover a-foreign-contract-is-an-axiom "the prover, axioms =" 'takes the contract of `hit::getpid` as an axiom, and no `--axiom` allows that'
prover a-rattle-name-is-copied-not-guessed "the prover" 'loop'
prover a-rattle-panic-runs-no-destructor "the prover, #![never_panics]" 'goal panic!abort-allowed'
prover a-value-is-linear-until-it-is-drop "the prover" "a value that can't be dropped is lost here"
prover an-operator-is-an-obligation-not-a-check "the prover" 'goal overflow_add-result'
prover proved-safe-is-not-proved-correct "the prover, #![total]" 'goal loop-smaller|give-loop-measure' hit_endless
while read -r t k; do grep -qx "P //$t/$k:$k" $W/got; r=$?; : >$W/hit; : >$W/clean; say $r $t "the prover alone accepts $k, so the gate is needed"; done <<S
a-clause-is-antt-not-rust hit_silent
a-name-in-a-clause-pattern-binds hit
break-the-body-to-test-the-contract hit
only-a-program-build-gives-a-verdict hit
a-value-is-linear-until-it-is-drop hit_derived
S

# ---- what the program does
x() { echo bazel-bin/$T/$1/${2:-$1}; }
T=a-verdict-bounds-no-stack-or-time
"$P/run-largest.sh" 60 0 $(x hit) >$W/hit 2>&1 </dev/null; H=$?; "$P/run-largest.sh" 60 0 $(x clean) >$W/clean 2>&1 </dev/null; K=$?
judge $T run-largest.sh 'SIGTRAP: it ran out of stack'
T=the-rust-dialect-is-not-rust
"$P/same-output.sh" $(x hit) $(x hit rustc) >$W/hit 2>&1 </dev/null; H=$?; "$P/same-output.sh" $(x clean) $(x clean rustc) >$W/clean 2>&1 </dev/null; K=$?
judge $T same-output.sh 'Rattle and rustc differ'

# ---- the contract, attacked
T=break-the-body-to-test-the-contract; python3 "$P/break_body.py" $T/clean >$W/clean 2>&1; K=$?
python3 "$P/break_body.py" $T/hit >$W/hit 2>&1; H=$?; judge $T break_body.py '`keep` is proved with the body `None` too'
python3 "$P/break_body.py" $T/hit_never >$W/hit 2>&1; H=$?; judge $T "break_body.py, a requires nobody can meet" '`give` is proved with the body `0` too'

# ---- the verdict that counts
T=only-a-program-build-gives-a-verdict; F=a-foreign-contract-is-an-axiom; S=a-verdict-is-of-the-sources-it-read
cp bazel-bin/$F/clean/clean.verdict.axioms $F/clean/axioms.lock; G init -q; G add -A; G commit -qm cases || exit 2
v() { "$P/verdict.sh" "$1" >$W/$2 2>$W/e; r=$?; [ $r != 2 ] || { tail -20 $W/e >&2; exit 2; }; }
v //$T/clean:clean clean; K=$r
for k in hit hit_library; do v //$T/$k:$k hit; H=$r; judge $T "verdict.sh, $k" 'verdict: no verdict: .* is a library or is built with proofs off'; done
f=$S/clean/src/main.rt; late=$P/cases/$S/hit/src/main.rt; v //$S/clean:clean clean; K=$r
cp "$late" $f; v //$S/clean:clean hit; H=$r; judge $S "verdict.sh, a dirty tree" 'verdict: dirty'; G checkout -q -- .
printf '#!/bin/bash\n"%s" "$@"; r=$?; cp "%s" %s; git checkout -q -- %s; exit $r\n' "$BAZEL" "$late" $f $f >$W/busy; chmod +x $W/busy
real=$BAZEL; BAZEL=$W/busy; v //$S/clean:clean hit; H=$r; BAZEL=$real; judge $S "verdict.sh, a file saved during the build" 'verdict: changed'
v //$F/clean:clean clean; K=$r; v //$F/hit_new:hit_new hit; H=$r; judge $F "verdict.sh, axioms.lock" 'verdict: axioms: the program rests on axioms'
echo "rattle: $ok as named, $bad not"; [ $bad = 0 ]
