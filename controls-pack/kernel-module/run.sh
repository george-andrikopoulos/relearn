#!/bin/bash
# run.sh: every case of the kernel-module pack. 0 all as named / 1 a disagreement / 2 a tool or a kernel is missing.
#   KDEBUG   a built source tree of a kernel with PROVE_LOCKING, DEBUG_ATOMIC_SLEEP, KASAN and DEBUG_KMEMLEAK
#   KCLANG   a built 7.0 or later source tree configured with clang 22     KOLD   the headers of a kernel before 6.4
#   KSIGN    the headers of a kernel with MODVERSIONS   KENFORCE its vmlinuz   SIGNED_KO a module of its own, unpacked
#   SPARSE, SMATCH   binaries that the KDEBUG tree accepts
#   ./setup.sh fetches and builds all of it:  KERNEL_MODULE_DIR=... ./setup.sh; . "$KERNEL_MODULE_DIR/env"; ./run.sh
#   PART=build or PART=vm runs one half of the cases, for a job with a time limit; the default is both
set -u
cd "$(dirname "$0")" && P=$PWD
miss=(); for t in gcc make openssl spatch pahole python3 modinfo modprobe nm qemu-system-x86_64 cpio "${SPARSE:-sparse}" "${SMATCH:-smatch}" "${CLANG:-clang-22}"; do command -v "$t" >/dev/null || miss+=("$t"); done
for v in KDEBUG KCLANG KOLD KSIGN KENFORCE SIGNED_KO; do [ -e "${!v-}" ] || miss+=($v); done
[ ${#miss[@]} = 0 ] || { echo "UNCHECKED: missing ${miss[*]}" >&2; exit 2; }
W=$(mktemp -d); trap 'r=$?; rm -rf "${W:?}"; [ $r != 2 ] || echo "UNCHECKED: the run stopped before the last case" >&2; exit $r' EXIT; ok=0; bad=0
judge() { if grep -qE -- "$3" $W/hit && [ ! -s $W/clean ]; then echo "ok    $1 [$2]"; ok=$((ok+1)); else echo "WRONG $1 [$2]"; sed 's/^/      hit:   /' $W/hit | head -5; sed 's/^/      clean: /' $W/clean | head -5; bad=$((bad+1)); fi; }
# mod TAG FILE NAME: a directory $W/m/NAME with one module, case.ko
mod() { local d=$W/m/$3; rm -rf $d; mkdir -p $d; cp "cases/$1/$2.c" $d/case.c; cp cases/$1/*.h $d/ 2>/dev/null; cp *.h $d/; echo 'obj-m := case.o' >$d/Kbuild; }
mk() { local d=$W/m/$1 t=${2:-$KDEBUG}; shift 2; make -C "$t" M=$d "$@" modules 2>&1 | grep -E 'error|ERROR'; }

if [ "${PART:-build}" = build ]; then
T=a-gpl-only-symbol-needs-a-gpl-module; for k in hit clean; do mod $T $k $k; mk $k "" >$W/$k; done; judge $T modpost "ERROR: modpost: GPL-incompatible module case.ko uses GPL-only symbol 'debugfs"
mod $T hit-faked f; mk f "" >/dev/null; ./module-gate.sh $W/m/f/case.ko --target "$KDEBUG" --source $W/m/f >$W/hit; ./module-gate.sh $W/m/clean/case.ko --target "$KDEBUG" --source $W/m/clean >$W/clean; judge $T "module-gate.sh --source" 'licence: MODULE_LICENSE is "GPL", and a source file says LicenseRef'
T=a-spinlock-disables-every-context-that-takes-it; for k in hit clean; do mod $T $k $k; mk $k "" >$W/$k; done; judge $T irq_lock.h 'error: passing argument 1 of .spin_lock. from incompatible pointer type'
for k in hit clean; do mod $T $k-guarded $k; mk $k "$KCLANG" LLVM=-22 CONTEXT_ANALYSIS_case.o=y KBUILD_MODPOST_WARN=1 | grep 'case\.c:' >$W/$k; done; judge $T "CONTEXT_ANALYSIS, __guarded_by" "error: writing variable 'pending' requires holding spinlock .*-Wthread-safety-analysis"
T=a-struct-for-user-space-is-zeroed-first; for k in hit clean; do mod $T $k $k; mk $k "" >$W/$k; done; judge $T uapi_record.h 'error: padding struct .*-Werror=padded'
T=an-allocation-from-a-count-uses-the-checked-helpers; for k in hit clean; do mod $T $k $k; mk $k "" >$W/$k; done; judge $T alloc_checked.h 'error: call to .__compiletime_assert_[0-9]+. declared with attribute error: run-time allocation size'

an() { mod $1 $2 $3; ./analyse.sh "$KDEBUG" $W/m/$3 >$W/$3 2>$W/e; [ $? != 2 ] || { cat $W/e; exit 2; }; }
T=a-user-pointer-is-copied-once-and-checked; an $T hit hit; an $T clean clean; judge $T "sparse noderef" 'sparse: case.c:7:.*dereference of noderef'; judge $T "user_copy.cocci return" 'user-copy: returns the count'; judge $T "user_copy.cocci ioctl" 'user-copy: dereferences the ioctl'; judge $T "user_copy.cocci twice" 'user-copy: len was already read'
T=a-struct-for-user-space-is-zeroed-first; an $T hit-smatch hit; an $T clean-smatch clean; judge $T smatch "smatch: case.c:.*check that 'r' doesn't leak information"
T=an-allocation-from-a-count-uses-the-checked-helpers; an $T hit-lint hit; an $T clean clean; judge $T open_multiply.cocci 'case.c:.*open-multiply: use'; judge $T "open_multiply.cocci earlier" 'case.c:.*open-multiply: the size was multiplied'
T=an-error-pointer-is-tested-with-is-err; an $T hit hit; an $T clean clean; judge $T err_ptr_null_test.cocci 'err-ptr: cls'
for k in hit clean; do spatch -D report --very-quiet --cocci-file "$KDEBUG"/scripts/coccinelle/null/eno.cocci cases/$T/$k.c >$W/$k 2>/dev/null; done; judge $T "the kernel's eno.cocci" 'allocation function on line'
T=a-message-on-a-hot-path-is-rate-limited; an $T hit hit; an $T clean clean; judge $T hot_message.cocci 'hot-message: on_irq is'; judge $T "hot_message.cocci timer" 'hot-message: tick is'
T=a-spinlock-disables-every-context-that-takes-it; an $T hit-plain hit; an $T clean-plain clean; judge $T irq_shared_lock.cocci 'irq-shared-lock: on_irq also takes lock in a hard interrupt; use spin_lock_irqsave in bump'
T=nothing-sleeps-in-atomic-context; an $T hit hit; an $T clean clean; judge $T sleep_in_atomic.cocci 'sleep-in-atomic: may sleep'
T=exit-waits-for-everything-init-started; an $T hit-timer hit; an $T clean-timer clean; judge $T freed_while_running.cocci 'freed-while-running: the callback'; judge $T "freed_while_running.cocci owner" 'freed-while-running: case_fops has no .owner'
# the shapes of real bug fixes: a source file each, read by one Coccinelle rule and not built
src() { local T=$1 c=$2 k; shift 2; for k in hit clean; do spatch -D report --very-quiet --cocci-file cocci/$c.cocci cases/$T/$k-source.c >$W/$k 2>&1; done; while [ $# != 0 ]; do judge $T "$c.cocci, $1" "$2"; shift 2; done; }
src a-user-pointer-is-copied-once-and-checked user_copy "through a local" 'user-copy: ret is the count' "no test" 'user-copy: left is the count'
src an-allocation-from-a-count-uses-the-checked-helpers open_multiply "sizeof times a count" 'source.c:4:.*open-multiply: use'
src an-error-pointer-is-tested-with-is-err err_ptr_null_test "IS_ERR" 'err-ptr: base is ERR_PTR' "PTR_ERR of NULL" 'err-ptr: clk may be NULL'
src nothing-sleeps-in-atomic-context sleep_in_atomic "a timer" 'may sleep, and tick runs as' "a called function" 'new_item may sleep'
src exit-waits-for-everything-init-started freed_while_running "end of exit" 'my_remove ends and the callback' "no stop" 'waits for poll' "RCU" 'free_entry may run after'
T=exit-waits-for-everything-init-started
gate() { ./module-gate.sh $W/m/$1/case.ko --target "$KDEBUG"; }
for k in hit clean; do mk $k "" >/dev/null; gate $k >$W/$k 2>&1; done; judge $T "module-gate.sh timer" 'unpaired: calls timer_setup'
for k in hit clean; do mod $T $k $k; mk $k "" >/dev/null; gate $k >$W/$k 2>&1; done; judge $T "module-gate.sh rcu" 'unpaired: calls call_rcu\(\) and never rcu_barrier'

T=a-module-is-built-by-its-target-kernels-tree; mod $T hit hit; mk hit "$KOLD" CC=gcc >/dev/null; mod $T clean clean; mk clean "$KSIGN" >/dev/null
for k in hit clean; do ./module-gate.sh $W/m/$k/case.ko --target "$KSIGN" >$W/$k 2>&1; done; judge $T module-gate.sh 'vermagic: built for 6\.'
T=an-in-kernel-api-is-checked-per-release; printf 'old\t%s\tCC=gcc\nnew\t%s\n' "$KOLD" "$KDEBUG" >$W/trees
for k in hit clean; do mod $T $k $k; ./build-matrix.sh $W/trees $W/m/$k | grep -v ' builds$' >$W/$k; done; judge $T build-matrix.sh "new FAILS: error: .*class_create"

T=a-module-is-tested-on-a-debug-kernel; C=cases/$T
./debug-kernel-gate.sh $C/hit.config $C/hit.log >$W/hit; ./debug-kernel-gate.sh $C/clean.config $C/clean.log >$W/clean; judge $T "debug-kernel-gate.sh config" 'CONFIG_PROVE_LOCKING is off'
./debug-kernel-gate.sh $C/clean.config $C/hit-report.log >$W/hit; judge $T "debug-kernel-gate.sh log" 'report: WARNING: inconsistent lock state'
T=a-module-is-signed-for-the-kernel-that-enforces-it; for k in hit clean; do mod $T $k $k; mk $k "$KSIGN" >/dev/null; done
openssl req -new -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=case -keyout $W/key.pem -out $W/key.crt 2>/dev/null && openssl x509 -in $W/key.crt -outform DER -out $W/key.der && "$KSIGN"/scripts/sign-file sha512 $W/key.pem $W/key.der $W/m/clean/case.ko || exit 2
for k in hit clean; do ./module-gate.sh $W/m/$k/case.ko --target "$KSIGN" --signed >$W/$k; done; judge $T "module-gate.sh --signed" 'unsigned: no signature'
./load-enforced.sh "$KENFORCE" $W/m/hit/case.ko >$W/hit; ./load-enforced.sh "$KENFORCE" "$SIGNED_KO" >$W/clean; judge $T load-enforced.sh 'Key was rejected by service'
./load-enforced.sh "$KENFORCE" $W/m/clean/case.ko >$W/hit; judge $T "load-enforced.sh, a key the kernel does not hold" 'Key was rejected by service|Required key not available'

# the rules of 2026-12-23
T=a-field-from-the-wire-declares-its-byte-order; an $T hit hit; an $T clean clean; judge $T "sparse base types" 'sparse: case.c:4:.*incorrect type in return expression \(different base types\)'
./wire-plain.sh cases/$T/hit-plain.c >$W/hit; ./wire-plain.sh cases/$T/clean.c >$W/clean; judge $T wire-plain.sh 'wire-plain: len of packed struct hdr is a plain u32'
T=an-allocation-under-a-reclaim-lock-does-no-reclaim; an $T hit hit; an $T clean clean; judge $T reclaim_lock.cocci 'reclaim-lock: GFP_KERNEL under a lock that scan takes'; judge $T "reclaim_lock.cocci shrinker" 'reclaim-lock: scan waits for a lock'
for k in hit-type clean; do mod $T $k $k; mk $k "" >$W/${k%-type}.o; done; mv $W/hit.o $W/hit; mv $W/clean.o $W/clean; judge $T "reclaim_lock.h" 'error: passing argument 1 of .mutex_lock[a-z_]*. from incompatible pointer type'
T=an-ioctl-struct-is-the-same-for-32-bit; an $T hit hit; an $T clean clean; judge $T compat_ioctl.cocci 'compat-ioctl: case_fops has an ioctl'
for k in hit clean; do ./ioctl-layout.sh cases/$T/$k.h >$W/$k 2>&1; done; judge $T ioctl-layout.sh 'ioctl-layout: struct set is 16 bytes with -m32 and 24 with -m64'
T=every-return-gives-back-the-lock; an $T hit hit; an $T clean clean; judge $T "smatch inconsistent returns" "smatch: case.c:.*inconsistent returns 'global &tbl_lock'"; judge $T "the kernel's mini_lock.cocci" 'preceding lock on line'
for k in hit clean; do mod $T $k $k; mk $k "$KCLANG" LLVM=-22 CONTEXT_ANALYSIS_case.o=y KBUILD_MODPOST_WARN=1 | grep 'case\.c:' >$W/$k; done; judge $T "CONTEXT_ANALYSIS, held on every path" "error: mutex 'tbl_lock' is (not held on every path through here|still held at the end)"
T=jiffies-are-compared-with-time-after; an $T hit hit; an $T clean clean; judge $T jiffies_compare.cocci 'jiffies-compare: jiffies compared as a number'; judge $T "jiffies_compare.cocci zero" 'jiffies-compare: used holds jiffies, is set to 0'; judge $T "jiffies_compare.cocci static" 'jiffies-compare: last starts at 0'
for k in hit-type clean; do mod $T $k $k; mk $k "" >$W/${k%-type}.o; done; mv $W/hit.o $W/hit; mv $W/clean.o $W/clean; judge $T jiffies_stamp.h 'error: invalid operands to binary <'
T=a-large-local-does-not-fit-the-kernel-stack; for k in hit clean; do mod $T $k $k; echo 'include $(src)/Kbuild.checked' >>$W/m/$k/Kbuild; cp Kbuild.checked $W/m/$k/; mk $k "" >$W/$k; done; judge $T "Kbuild.checked, -Wframe-larger-than" 'error: the frame size of [0-9]+ bytes is larger than 1024 bytes'
for k in hit-chain clean; do mod $T $k $k; mk $k "$KSIGN" KCFLAGS=-fcallgraph-info=su >/dev/null; ./stack-chain.py $W/m/$k >$W/${k%-chain}.o; done; mv $W/hit.o $W/hit; mv $W/clean.o $W/clean; judge $T "stack-chain.py depth" 'stack-chain: [0-9]+ bytes, more than 2048: .*c1[^ ]* [0-9]+ > c2[^ ]* [0-9]+ > c3'; judge $T "stack-chain.py recursion" 'calls itself, so its depth has no limit here: walk > walk'
fi

# on the debug kernel, each module in its own boot, and the gate reads the boot log
if [ "${PART:-vm}" = vm ]; then
boot() { rm -rf $W/t; mkdir $W/t; cp $W/m/$1/case.ko init-steps.sh $W/t/; echo "dmesg -c >/dev/null; $2"'; dmesg; echo; echo "TAINTED $(cat /proc/sys/kernel/tainted)"; awk "/debug_locks/{print \"LOCKDEP\", \$2}" /proc/lockdep_stats' >$W/s
	MEM=3072 ./vm-run.sh "$KDEBUG"/arch/x86/boot/bzImage $W/t $W/s 180 loglevel=5 >$W/log 2>$W/e || grep -aqE 'BUG:|Oops|Kernel panic' $W/log || { cat $W/e >&2; exit 2; }; }   # a crash is a finding
load='insmod /t/case.ko; sleep 1; rmmod case; sleep 2'
for r in "nothing-sleeps-in-atomic-context hit clean BUG:.sleeping.function.called.from.invalid.context" "a-spinlock-disables-every-context-that-takes-it hit-run clean-run inconsistent.lock.state" "exit-waits-for-everything-init-started hit-run clean-run (BUG:|Oops:|KASAN:)" "an-allocation-under-a-reclaim-lock-does-no-reclaim hit clean possible.circular.locking.dependency" "every-return-gives-back-the-lock hit-run clean-run WARNING:.lock.held.when.returning.to.user.space"; do set -- $r
	for k in $2 $3; do mod $1 $k $k; mk $k "" >$W/e; boot $k "$load"; ./debug-kernel-gate.sh "$KDEBUG/.config" $W/log >$W/${k%%-*} 2>&1; done; judge $1 "debug kernel in a VM" "report: .*$4"; done
T=init-unwinds-in-reverse-what-it-did; for k in hit clean; do mod $T $k $k; mk $k "" KCFLAGS=-DINIT_STEP_TEST >$W/e; boot $k '/bin/sh /t/init-steps.sh /t/case.ko'; { grep -a 'init-steps:' $W/log | grep -v ' steps unwound'; grep -aq init-steps: $W/log || echo "init-steps did not report"; } >$W/$k; done; judge $T "init_step.h, init-steps.sh" 'step 2 failed and left: .*case_region'
fi
echo "kernel-module${PART:+ $PART}: $ok as named, $bad not"; [ $bad = 0 ]
