#!/bin/bash
# run.sh: every case of the ebpf pack. 0 all as named / 1 a disagreement / 2 a tool or a kernel is missing.
# BPF_KERNELS: a file with one `name<TAB>vmlinuz<TAB>System.map` a line; include 5.10 and 6.1 or 6.6, and end with 7.0 or later.
#   ./setup.sh fetches them:  EBPF_KERNELS_DIR=... ./setup.sh; . "$EBPF_KERNELS_DIR/env"; ./run.sh
set -u
cd "$(dirname "$0")" && P=$PWD
miss=(); for t in "${AST_GREP:-ast-grep}" clang cc perl spatch llvm-readelf bpftool pahole qemu-system-x86_64 cpio; do command -v $t >/dev/null || miss+=($t); done
[ -s "${BPF_KERNELS-}" ] || miss+=("BPF_KERNELS"); [ ${#miss[@]} = 0 ] || { echo "UNCHECKED: missing ${miss[*]}" >&2; exit 2; }
W=$(mktemp -d); trap 'r=$?; rm -rf "${W:?}"; [ $r != 2 ] || echo "UNCHECKED: the run stopped before the last case" >&2; exit $r' EXIT; mkdir $W/{o,m,t,u}; ok=0; bad=0; hold=0
cut -f1,2 "$BPF_KERNELS" >$W/kernels; mapfile -t maps < <(cut -f3 "$BPF_KERNELS")
inc=-I/usr/include/$(cc -dumpmachine)
obj() { clang -g -O2 --target=bpf -mcpu="${CPU:-v3}" -D__TARGET_ARCH_x86 $inc -I. -Wall -Werror=unused-result -include bpf_checked.h -MD -MF "$2.d" ${DEF-} -c "$1" -o "$2" 2>&1; }
coc() { spatch -D report --very-quiet --macro-file cocci/macros.h --cocci-file cocci/$1.cocci "$2" 2>&1; }
# judge TAG CONTROL REGEX: $W/hit must hold REGEX, $W/clean must be empty
judge() { if grep -qE -- "$3" $W/hit && [ ! -s $W/clean ]; then echo "ok    $1 [$2]"; ok=$((ok+1)); else echo "WRONG $1 [$2]"; sed 's/^/      hit:   /' $W/hit | head -5; sed 's/^/      clean: /' $W/clean | head -5; bad=$((bad+1)); fi; }

T=a-full-map-refuses-the-update; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/x.o >$W/$k; done; judge $T bpf_checked.h 'error: ignoring return value .*bpf_must_check|ignoring return value.*-Werror,-Wunused-result'
T=a-dropped-event-is-counted; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/x.o >$W/$k; done; judge $T bpf_checked.h 'ignoring return value'
for k in hit clean; do { coc drop_uncounted cases/$T/$k.bpf.c; } >$W/$k; done; judge $T drop_uncounted.cocci 'drop-uncounted: the buffer refused'
for k in hit clean; do coc drop_uncounted cases/$T/$k.c >$W/$k; done; judge $T "drop_uncounted.cocci lost_cb" 'drop-uncounted: perf_buffer__new'
for k in hit clean; do coc drop_uncounted cases/$T/$k-unread.bpf.c >$W/$k; done; judge $T "drop_uncounted.cocci, an unread result" 'drop-uncounted: the result of bpf_ringbuf_output'
T=a-probe-runs-on-the-core-it-traces; for k in hit clean; do DEF=-DBPF_ISOLATED_CORES obj cases/$T/$k.bpf.c $W/u/x.o >$W/$k; done; judge $T "bpf_checked.h -DBPF_ISOLATED_CORES" 'static assertion failed.*BPF_RB_NO_WAKEUP'
T=a-shared-bpf-counter-is-per-cpu-or-atomic; for k in hit clean; do coc shared_plain_add cases/$T/$k.bpf.c >$W/$k; done; judge $T shared_plain_add.cocci 'shared-plain-add: & ?counts'; judge $T "shared_plain_add.cocci global" 'shared-plain-add: global total'
T=a-skeleton-is-configured-before-load; for k in hit clean; do coc skeleton_late_write cases/$T/$k.c >$W/$k; done; judge $T skeleton_late_write.cocci 'late-rodata: target_tgid'
T=a-bpf-record-is-defined-once; for k in hit clean; do DEF="-DRECORD=\"$k.h\" -Icases/$T" obj cases/$T/program.bpf.c $W/u/$k.o >$W/$k; done; judge $T bpf_record.h 'error: padding struct .*-Wpadded'
for k in hit clean; do cc -g -I. -Icases/$T cases/$T/$k-loader.c -o $W/u/$k-loader && ./record-layout.sh $W/u/clean.o $W/u/$k-loader >$W/$k 2>&1; done; judge $T record-layout.sh 'struct exec_event differs'
for k in hit clean; do coc value_after_delete cases/$T/$k-delete.bpf.c >$W/$k; done; judge $T value_after_delete.cocci "value-after-delete: "
for k in hit clean; do coc value_after_delete cases/$T/$k-wrapped.bpf.c >$W/$k; done; judge $T "value_after_delete.cocci, wrapped helpers" "value-after-delete: "
for k in hit clean; do coc record_unset cases/$T/$k-unset.bpf.c >$W/$k; done; judge $T record_unset.cocci 'record-unset: e goes out'
T=a-packet-header-may-not-be-in-the-linear-part; for k in hit clean; do coc stale_header cases/$T/$k.c >$W/$k; done; judge $T stale_header.cocci 'stale-header: base was read'
T=a-kfunc-is-probed-on-the-running-kernel; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T object-gate.sh 'strong-ksym: bpf_rcu_read_lock'
T=a-kernel-field-is-read-through-core; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T object-gate.sh 'no-core: hit.bpf.c defines struct task_struct'
for k in hit clean; do coc raw_kernel_offset cases/$T/$k.bpf.c >$W/$k; done; judge $T raw_kernel_offset.cocci 'raw-offset'
T=a-kprobe-names-a-symbol-the-compiler-chose; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh --maps "${maps[@]}" -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T "object-gate.sh --maps" 'probe-target: kprobe/blk_account_io_start: System.map\S+ has no'
T=a-bpf-program-lives-as-long-as-its-last-reference; for k in hit clean; do coc attach_without_link cases/$T/$k.c >$W/$k; done; judge $T attach_without_link.cocci 'attach-without-link'

T=a-bpf-timestamp-names-its-clock; for k in hit clean; do { obj cases/$T/$k.bpf.c $W/u/x.o; cc -I. -c cases/$T/$k.c -o $W/u/x.o 2>&1; } >$W/$k; done; judge $T "bpf_clock.h in the program" "poisoned identifier 'bpf_ktime_get_ns'|attempt to use a poisoned identifier"; judge $T "bpf_clock.h in the loader" "incompatible type for argument 1 of .wall_ns"
for k in hit clean; do coc mono_stamp_out cases/$T/$k.bpf.c >$W/$k; done; judge $T mono_stamp_out.cocci 'mono-stamp-out: ts is CLOCK_MONOTONIC'
coc mono_stamp_out cases/$T/hit-sum.bpf.c >$W/hit; judge $T "mono_stamp_out.cocci sum" 'hit-sum.*CLOCK_MONOTONIC is added to boot_time'
T=a-map-walk-is-not-a-snapshot; for k in hit clean; do coc walk_after_delete cases/$T/$k.c >$W/$k; done; judge $T walk_after_delete.cocci 'hit.c:5:.*walk-after-delete'; judge $T "walk_after_delete.cocci same key" 'hit.c:16:.*walk-after-delete'
for k in hit clean; do "${AST_GREP:-ast-grep}" scan --report-style short -r go/map_walk.yml cases/$T/$k.go >$W/$k 2>/dev/null; done; judge $T "map_walk.yml map-iterator-err" 'hit.go:8:.*map-iterator-err'; judge $T "map_walk.yml map-iterator-delete" 'hit.go:10:.*map-iterator-delete'; judge $T "map_walk.yml map-step-delete" 'map-step-delete'
T=a-packet-header-may-not-be-in-the-linear-part; for k in hit clean; do coc short_packet cases/$T/$k.bpf.c >$W/$k; done; judge $T short_packet.cocci 'short-packet: classify compares'
T=a-syscall-number-needs-its-abi; for k in hit clean; do ./syscall-abi.sh cases/$T/$k.bpf.c cases/$T/$k-seccomp.c >$W/$k 2>&1; done; judge $T syscall-abi.sh 'reads the number of every system call'; judge $T "syscall-abi.sh seccomp" 'tests nr and never arch'; ./syscall-abi.sh cases/$T/hit-x32.c >$W/hit; judge $T "syscall-abi.sh x32" 'x32 numbers'

# the load matrix: one VM for each kernel, every object of these cases in it
for T in a-bounds-check-is-on-the-register-it-guards a-bpf-program-loads-on-every-kernel-it-ships-to a-kfunc-is-probed-on-the-running-kernel a-kernel-field-is-read-through-core a-per-cpu-buffer-has-one-user-at-a-time; do
	for k in hit clean; do [ $T.$k = a-kernel-field-is-read-through-core.hit ] || CPU=v2 obj cases/$T/$k.bpf.c $W/m/$T.$k.o >>$W/build; done; done
./load-matrix.sh $W/kernels $W/m/*.o >$W/matrix 2>&1; r=$?; tail -1 $W/matrix
if [ $r = 2 ]; then cat $W/matrix >&2; exit 2; fi
mat() { grep -F " $1.hit.o" $W/matrix >$W/hit; grep -F " $1.clean.o" $W/matrix | grep -v 'LOAD [^ ]* ok$' >$W/clean; judge $1 "load-matrix.sh${3-}" "$2"; }
mat a-bounds-check-is-on-the-register-it-guards 'REJECT.*unbounded memory access'
mat a-bpf-program-loads-on-every-kernel-it-ships-to 'REJECT.*(invalid func|unknown func)'
mat a-kfunc-is-probed-on-the-running-kernel "REJECT.*extern \(func ksym\) 'bpf_rcu_read_lock'"
mat a-per-cpu-buffer-has-one-user-at-a-time 'PERCPU .* scratch 2 read_p write_p'
grep ' a-kernel-field-is-read-through-core.clean.o' $W/matrix | grep -q REJECT && { echo "WRONG a-kernel-field-is-read-through-core clean object refused"; bad=$((bad+1)); }

# two cases that need a running kernel: the newest in the list
image=$(tail -1 $W/kernels | cut -f2); T=a-bpf-loader-holds-cap-bpf-not-root
cc -static -I. cases/$T/loader.c -o $W/t/loader -lbpf -lelf -lz -lzstd && cc -static cases/$T/as_loader.c -o $W/t/as_loader || exit 2
cp $W/m/a-bpf-program-loads-on-every-kernel-it-ships-to.clean.o $W/t/plain.o
for k in hit clean; do ./vm-run.sh $image $W/t cases/$T/$k.sh >$W/$k || exit 2; done
grep -q 'loaded without root' $W/clean && grep -q 'status 0' $W/clean && : >$W/clean; judge $T bpf_loader_guard.h 'refusing to run as root'
T=a-bpf-program-lives-as-long-as-its-last-reference; obj cases/$T/count.bpf.c $W/t/count.o; cc -static bpf_leftovers.c -o $W/t/bpf_leftovers -lbpf -lelf -lz -lzstd || exit 2; : >$W/t/expected
for k in hit clean; do cc -static cases/$T/$k.c -o $W/t/$k -lbpf -lelf -lz -lzstd || exit 2; echo "/t/$k /t/count.o; sleep 1; /t/bpf_leftovers /t/expected" >$W/s; ./vm-run.sh $image $W/t $W/s | grep -vE '^(==BEGIN.*|attached|)$' >$W/$k; done; judge $T bpf_leftovers.c 'LEFTOVER count_packets'

# the same packet and the same call, given in two ways: the oldest kernel for the call, the newest for both
for t in linear_part syscall_twins; do cc -static -O1 $t.c -o $W/t/$t -lbpf -lelf -lz -lzstd || exit 2; done
for k in hit clean; do for T in a-packet-header-may-not-be-in-the-linear-part a-syscall-number-needs-its-abi; do CPU=v2 obj cases/$T/$k.bpf.c $W/t/${T:2:6}-$k.o || exit 2; done
	echo "/t/linear_part /t/packet-$k.o || [ \$? = 1 ] || echo cannot" >$W/s; ./vm-run.sh $image $W/t $W/s | grep -vE '^(==BEGIN.*|)$' >$W/linear-$k
	echo "/t/syscall_twins /t/syscal-$k.o || [ \$? = 1 ] || echo cannot" >$W/s; for i in $image $(head -1 $W/kernels | cut -f2); do ./vm-run.sh $i $W/t $W/s | grep -vE '^(==BEGIN.*|)$'; done >$W/twins-$k; done
! grep -h cannot $W/linear-* $W/twins-* || { cat $W/linear-* $W/twins-* >&2; exit 2; }
cp $W/linear-hit $W/hit; cp $W/linear-clean $W/clean; judge a-packet-header-may-not-be-in-the-linear-part linear_part.c 'classify returns 2 for a tcp packet, and 0 when its transport header is in a fragment'
cp $W/twins-hit $W/hit; cp $W/twins-clean $W/clean; judge a-syscall-number-needs-its-abi "bpf_syscall.h, syscall_twins.c" 'getpid through int 0x80 is counted as 20'

echo "ebpf: $ok as named, $bad not"; [ $bad = 0 ]
