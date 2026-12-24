#!/bin/bash
# run.sh   Every case through its control. 0 all as named / 1 a disagreement / 2 a tool or this machine cannot check
# Needs cargo, rustc and clippy, the crates in Cargo.lock already fetched, Linux with four cores, and seccomp.
set -u; export LC_ALL=C.UTF-8
cd "$(dirname "$0")" || exit 2
for t in cargo rustc clippy-driver; do command -v $t >/dev/null || { echo "UNCHECKED: $t is not installed" >&2; exit 2; }; done
[ "$(uname -s)" = Linux ] && [ "$(nproc)" -ge 4 ] || { echo "UNCHECKED: needs Linux and four cores" >&2; exit 2; }
W=$(mktemp -d); trap 'r=$?; rm -rf "${W:?}"; [ $r != 2 ] || echo "UNCHECKED: the run stopped before the last case" >&2; exit $r' EXIT
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$W/target} CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2} CLIPPY_CONF_DIR=$PWD
cargo build -q --release --offline --locked >$W/log 2>&1 || { cat $W/log >&2; echo "UNCHECKED: the library did not build (run cargo fetch --locked once)" >&2; exit 2; }
RUSTFLAGS="--cfg loom" cargo build -q --release --offline --locked --target-dir $CARGO_TARGET_DIR/loom >$W/log 2>&1 || { cat $W/log >&2; exit 2; }
D=$CARGO_TARGET_DIR/release; L=$CARGO_TARGET_DIR/loom/release
lib() { find $1 -name "lib$2-*.rlib" -printf '%T@ %p\n' | sort -rn | sed -n '1s/^[^ ]* //p'; }   # cargo's directory layout differs by version
seek() { find $1 -name '*.rlib' -printf '-L dependency=%h\n' | sort -u; }
SEEK=$(seek $D); ok=0; bad=0
say() { # tag control hit-evidence ; the output of each side is in $W/hit.out and $W/clean.out
	if [ "$HIT" != 0 ] && [ "$CLEAN" = 0 ] && grep -qF -- "$3" $W/hit.out; then ok=$((ok+1)); echo "ok    $1 [$2]"
	else bad=$((bad+1)); echo "WRONG $1 [$2] hit=$HIT clean=$CLEAN"; head -12 $W/hit.out | sed 's/^/      hit:   /'; head -12 $W/clean.out | sed 's/^/      clean: /'; fi
}
compile() { # driver source output
	$1 --edition 2024 -O "$2" -o "$3" $SEEK --extern hot_path="$(lib $D hot_path)" --extern libc="$(lib $D libc)"
}
side() { # mode case output [arguments]: sets R
	local src=cases/$T/$2.rs out=$3; local mode=$1; shift 3
	case $mode in
	compile) compile rustc $src $W/x >$out 2>&1; R=$? ;;
	clippy) compile clippy-driver $src $W/x >$out 2>&1; R=$? ;;
	nostd) rustc --edition 2024 -O --crate-type lib --crate-name x $src -o $W/x.rlib >$out 2>&1; R=$? ;;
	run) compile rustc $src $W/x >$out 2>&1 || { cat $out >&2; echo "UNCHECKED: $src did not build" >&2; exit 2; }; timeout 120 ${ON-} $W/x "$@" >$out 2>&1; R=$? ;;
	loom) rustc --edition 2024 -O --cfg loom $src -o $W/x $(seek $L) --extern loom="$(lib $L loom)" --extern hot_path="$(lib $L hot_path)" >$out 2>&1 || { cat $out >&2; exit 2; }; timeout 120 $W/x >$out 2>&1; R=$? ;;
	esac
}
try() { # tag mode control evidence [hit] [clean] [hit argument] [clean argument]
	T=$1; side $2 ${5:-hit} $W/hit.out ${7-}; HIT=$R; side $2 ${6:-clean} $W/clean.out ${8-}; CLEAN=$R; say $1 "$3" "$4"
}
runs() { # tag control: the clean case holds its own assertions
	T=$1; side run clean $W/clean.out
	if [ $R = 0 ]; then ok=$((ok+1)); echo "ok    $1 [$2]"; else bad=$((bad+1)); echo "WRONG $1 [$2]"; cat $W/clean.out; fi
}

T=no-allocation-on-the-hot-path
try $T run "alloc_count::Counting" "the hot path entered the allocator"
try $T nostd "a no_std crate without alloc" "cannot find type \`Vec\`" hit_no_std clean_no_std
try allocated-is-not-resident run "usage::Resident, assert_resident" "page faults: write to every page at startup"
try no-syscall-on-a-bounded-path run "syscalls::assert_no_syscalls" "the bounded path made a system call"
try no-false-sharing-on-a-hot-line compile "lines::separate_lines!" "two hot fields can share a cache line"
T=a-structure-keeps-the-regime-it-was-proved-under
try $T compile "mpsc::Consumer, not Clone" "no method named \`clone\` found"
try $T compile "mpsc::Consumer, not Sync" "cannot be shared between threads safely" hit_shared
T=transient-state-is-not-a-terminal-state
try $T compile "mpsc::Pop, an exhaustive match" "\`Pop::Retry\` not covered"
try $T clippy "clippy::wildcard_enum_match_arm" "wildcard match will also match any future added variants" hit_wildcard
T=a-queue-without-a-bound-has-no-overload-behaviour
try $T compile "queue::bounded" "this function takes 2 arguments but 1 argument was supplied"
try $T clippy "clippy.toml, unbounded constructors" "use of a disallowed method \`std::sync::mpsc::channel\`" hit_lint
runs $T "queue::OnFull does what it says"
try no-retry-loop-on-a-contended-path clippy "clippy.toml, compare_exchange" "retries grow with the writers"
T=no-coordinated-omission
try $T compile "open_loop::Due" "expected \`Due\`, found \`Instant\`"
try $T clippy "clippy.toml, Instant::elapsed" "use of a disallowed method \`std::time::Instant::elapsed\`" hit_lint
runs $T "open_loop: one stall is late for every request it delayed"
try answer-the-requirement-at-its-layer run "cores::assert_cores_owned" "threads that may run on a protected core: [Intruder { thread: \"worker\", core: 2 }]"
try no-stall-inside-a-publication-window run "publication::assert_producers_not_below" "it can be stopped inside a publication"
try verify-ordering-on-the-weakest-target loom "loom" "published before it was written"

T=a-cpu-number-is-not-below-the-cpu-count
try $T compile "cpu_slots::CpuId" "cannot be indexed by \`CpuId\`" hit_type
try $T clippy "clippy.toml, sched_getcpu" "use of a disallowed method \`libc::sched_getcpu\`"
ON=./on-last-cpu.sh; try $T run on-last-cpu.sh "index out of bounds"; ON=
T=a-sleeper-looks-again-after-it-says-it-sleeps
try $T loom "loom, no fence" "deadlock"
try $T loom "loom, no second look" "deadlock" hit_one_look
try $T compile "wake::Sleeper::wait" "this method takes 1 argument but 0 arguments were supplied" hit_type clean_type

# The machine check reads files, so each setting is tried in a directory of samples.
set_up() { # directory governor no_turbo clock isolated nohz_full swap thp flags
	local c=$1/sys/devices/system/cpu s=$1/sys/devices/system/clocksource/clocksource0 t=$1/sys/kernel/mm/transparent_hugepage
	mkdir -p $c/cpu3/cpufreq $c/intel_pstate $s $t $1/proc
	echo $2 >$c/cpu3/cpufreq/scaling_governor; echo $3 >$c/intel_pstate/no_turbo; echo $4 >$s/current_clocksource
	echo $5 >$c/isolated; echo $6 >$c/nohz_full; { echo "Filename Type Size"; [ $7 = off ] || echo "/swap file 1"; } >$1/proc/swaps
	echo "$8" >$t/enabled; echo "flags : fpu $9" >$1/proc/cpuinfo
}
NEVER="always madvise [never]"; n=0
T=a-measurement-matches-the-regime-it-reports
set_up $W/good performance 1 tsc 2-3 2-3 off "$NEVER" tsc
try $T compile "measure::Measured<Warm> for a Budget<Cold>" "expected \`&Measured<Cold>\`, found \`&Measured<Warm>\`"
while IFS='|' read -r want a b c d e f g h; do
	n=$((n+1)); set_up $W/m$n $a $b $c $d $e $f "$g" "$h"
	try $T run "machine::Ready refuses $want" "$want" hit_machine clean $W/m$n $W/good
done <<S
Governor("powersave")|powersave|1|tsc|2-3|2-3|off|$NEVER|tsc
TurboOn|performance|0|tsc|2-3|2-3|off|$NEVER|tsc
ClockSource("hpet")|performance|1|hpet|2-3|2-3|off|$NEVER|tsc
NotIsolated(3)|performance|1|tsc|2|2-3|off|$NEVER|tsc
TickNotStopped(3)|performance|1|tsc|2-3|2|off|$NEVER|tsc
SwapOn|performance|1|tsc|2-3|2-3|on|$NEVER|tsc
ThpAlways|performance|1|tsc|2-3|2-3|off|[always] madvise never|tsc
VirtualMachine|performance|1|tsc|2-3|2-3|off|$NEVER|tsc hypervisor
S
[ $n = 8 ] || { echo "UNCHECKED: the machine cases were not read" >&2; exit 2; }

# The queue itself, in every interleaving loom tries.
T=transient-state-is-not-a-terminal-state
if RUSTFLAGS="--cfg loom" timeout 600 cargo test -q --release --offline --locked --target-dir $CARGO_TARGET_DIR/loom --test mpsc >$W/log 2>&1 && grep -q '1 passed' $W/log
then ok=$((ok+1)); echo "ok    $T [loom: the window is reached and no item is lost]"
else bad=$((bad+1)); echo "WRONG $T [loom]"; tail -15 $W/log; fi
echo "low-latency: $ok as named, $bad not"; [ $bad = 0 ]
