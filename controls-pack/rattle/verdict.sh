#!/bin/bash
# verdict.sh //PACKAGE:PROGRAM   Run in CI, at the root of a clean checkout that nothing else writes to.
#   0 a whole-program verdict on the committed text, with the axioms it is committed with / 1 not / 2 could not check
# [R:a-verdict-is-of-the-sources-it-read] [R:only-a-program-build-gives-a-verdict] [R:a-foreign-contract-is-an-axiom]
# The axioms are PACKAGE/axioms.lock: a copy of NAME.verdict.axioms that a person has read. BAZEL names the program.
set -u; B=${BAZEL:-bazel}
[[ ${1-} == //*:* ]] && command -v "$B" >/dev/null && H=$(git rev-parse HEAD) || { echo "usage: verdict.sh //PACKAGE:PROGRAM, in a git checkout, with bazel" >&2; exit 2; }
p=${1#//}; n=${p#*:}; p=${p%%:*}; no() { echo "verdict: $1: $2"; exit 1; }
clean() { [ -z "$(git status --porcelain --untracked-files=all)" ]; }
clean || no dirty "the tree is not the commit, so a verdict would be of text that no commit holds"
v=bazel-bin/$p/$n.verdict; rm -f -- "$v" "$v.axioms" 2>/dev/null || { echo "verdict: cannot remove the last verdict" >&2; exit 2; }
stamp=$(mktemp) || exit 2; trap 'rm -f -- "$stamp"' EXIT
"$B" build ${BAZEL_FLAGS-} "$1" >&2 || no refused "$1 did not build"
written=$(git ls-files -z | xargs -0 -r sh -c 'for f; do [ ! "$f" -nt "$0" ] || echo "$f"; done' "$stamp")
clean && [ "$(git rev-parse HEAD)" = "$H" ] && [ -z "$written" ] || no changed "a source was written while it was being verified"
[ -s "$v" ] || no "no verdict" "$1 is a library or is built with proofs off; name a proved program"
if [ -e "$v.axioms" ]; then diff -u "$p/axioms.lock" "$v.axioms" || no axioms "the program rests on axioms that $p/axioms.lock does not hold"
elif [ -s "$p/axioms.lock" ]; then no axioms "$p/axioms.lock lists axioms that the program no longer has"; fi
echo "verdict: $1 at commit $H, sha256 $(sha256sum <"$v" | cut -c1-64)"
