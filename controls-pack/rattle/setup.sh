#!/bin/bash
# setup.sh   Fetch Rattle and Bazel into $RATTLE_DIR and build the prover there, for run.sh. 0 ready / 2 not
#   RATTLE_DIR   a folder on a Linux file system, about 9 GB: Bazel keeps its output base and its downloads in it too.
#   RATTLE_COMPILER   the compiler that Rattle's own ./bootstrap.sh made at this commit. There is no release to download,
#                and the bootstrap takes 4 to 6 hours on 12 cores with 32 GiB, so do it once and keep the file.
#   BAZEL_JOBS   default 2     BAZEL_MEMORY   in MB, default 9000     STEP=fetch or STEP=build: only that part
# Run it again after a break: it goes on. Then:  . "$RATTLE_DIR/env"; ./run.sh
# Nothing is installed. The commit is the one in tools.txt; Bazel fetches the modules and toolchains whose
# versions Rattle's MODULE.bazel names, and checks each against the checksum its registry or rule states.
set -u; cd "$(dirname "$0")" || exit 2; no() { echo "setup: $*" >&2; exit 2; }
[ -n "${RATTLE_DIR-}" ] || no "set RATTLE_DIR to a folder of your own"
[ "$(uname -sm)" = "Linux x86_64" ] || no "the pinned Bazel is for Linux on x86-64"
C=$(sed -n 's/^rattle\t\([0-9a-f]*\).*/\1/p' tools.txt); V=9.3.1; SUM=7f775b54bbec487efaf0f49ccda1d2ed02cd34f582edfdd6aeeec76e39ef585c
miss=; for t in git curl gcc g++ python3; do command -v $t >/dev/null || miss="$miss $t"; done
[ -z "$miss" ] || no "missing tools. On Ubuntu: apt install$miss"
mkdir -p "$RATTLE_DIR" && D=$(cd "$RATTLE_DIR" && pwd) || no "cannot make $RATTLE_DIR"
if [ ! -x $D/bazel ]; then
	curl -fsSL --retry 5 -C - -o $D/bazel.part "https://github.com/bazelbuild/bazel/releases/download/$V/bazel-$V-linux-x86_64" || no "Bazel did not arrive; run this again"
	echo "$SUM  $D/bazel.part" | sha256sum -c --quiet || { rm -f $D/bazel.part; no "Bazel has another checksum"; }
	chmod 755 $D/bazel.part && mv $D/bazel.part $D/bazel
fi
[ -d $D/checkout/.git ] || git init -q $D/checkout
[ "$(git -C $D/checkout rev-parse HEAD 2>/dev/null)" = "$C" ] || { git -C $D/checkout fetch -q --depth 1 https://github.com/anthropics/rattle "$C" && git -C $D/checkout checkout -q FETCH_HEAD; } || no "Rattle did not arrive; run this again"
[ "$(git -C $D/checkout rev-parse HEAD)" = "$C" ] || no "Rattle is at another commit"
[ "$(cat $D/checkout/rattle/.bazelversion)" = $V ] || no "Rattle asks for another Bazel"
# The last two stages of the bootstrap are equal byte for byte, so its result has a checksum.
R=$D/checkout/rattle; CS=f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
[ -e $R/build/rattle ] || [ -z "${RATTLE_COMPILER-}" ] || { mkdir -p $R/build && cp "$RATTLE_COMPILER" $R/build/rattle && chmod 755 $R/build/rattle; } || no "cannot copy $RATTLE_COMPILER"
[ -e $R/build/rattle ] || no "no compiler. Set RATTLE_COMPILER, or build it: (cd $D/checkout/antt && rustup target add x86_64-unknown-linux-musl) && $R/bootstrap.sh"
echo "$CS  $R/build/rattle" | sha256sum -c --quiet || { [ -n "${ANY_COMPILER-}" ] && echo "setup: this compiler is not the one the cases were run with" >&2; } || no "another compiler than the cases were run with; ANY_COMPILER=1 takes it"
cat >$D/bazelrc <<S
startup --host_jvm_args=-Xmx2g
startup --output_base=$D/ob
startup --output_user_root=$D/user
common --repository_cache=$D/repos
build --local_resources=cpu=${BAZEL_JOBS:-2}
build --local_resources=memory=${BAZEL_MEMORY:-9000}
S
echo "export RATTLE='$D/checkout/rattle' BAZEL='$D/bazel' RATTLE_BAZELRC='$D/bazelrc' BAZEL_FLAGS=--jobs=${BAZEL_JOBS:-2}" >$D/env
[ "${STEP-}" != fetch ] || { echo "rattle setup: fetched into $D; the prover is not built"; exit 0; }
# One proved program in a workspace like the one run.sh makes: building it builds the whole prover.
. $D/env; w=$D/warm; mkdir -p $w && cp -r cases/a-verdict-is-of-the-sources-it-read/clean $w/ && mkdir -p $w/clean/proofs || no "cannot make $w"
echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >$w/clean/proofs/Lib.antt
cat workspace.bazelrc $D/bazelrc >$w/.bazelrc; cp $D/checkout/rattle/.bazelversion $w/
{ printf 'module(name = "cases")\nbazel_dep(name = "rattle")\nlocal_path_override(module_name = "rattle", path = "%s")\n' "$RATTLE"
  sed -n '/^bazel_dep(name = "rules_rust"/p; /^rust = use_extension/,/^)/p' "$RATTLE/MODULE.bazel"
  printf 'use_repo(rust, "rust_toolchains")\nregister_toolchains("@rust_toolchains//:all")\n'; } >$w/MODULE.bazel
(cd $w && "$BAZEL" build $BAZEL_FLAGS //clean:clean) >$D/build.log 2>&1 || { tail -5 $D/build.log >&2; no "the prover is not built yet; run this again"; }
[ -s $w/bazel-bin/clean/clean.verdict ] || no "the build gave no verdict"
echo "rattle setup: ready in $D, $(du -sh $D | cut -f1)"
