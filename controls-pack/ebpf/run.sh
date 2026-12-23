#!/bin/bash
# run.sh: every case of the ebpf pack. 0 all as named / 1 a disagreement / 2 a tool or a kernel is missing.
# BPF_KERNELS: a file with one `name<TAB>vmlinuz<TAB>System.map` a line; include 5.10 and 6.1 or 6.6.
set -u
cd "$(dirname "$0")" && P=$PWD
miss=(); for t in clang cc perl spatch llvm-readelf bpftool pahole qemu-system-x86_64 cpio; do command -v $t >/dev/null || miss+=($t); done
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
T=a-probe-runs-on-the-core-it-traces; for k in hit clean; do DEF=-DBPF_ISOLATED_CORES obj cases/$T/$k.bpf.c $W/u/x.o >$W/$k; done; judge $T "bpf_checked.h -DBPF_ISOLATED_CORES" 'static assertion failed.*BPF_RB_NO_WAKEUP'
T=a-shared-bpf-counter-is-per-cpu-or-atomic; for k in hit clean; do coc shared_plain_add cases/$T/$k.bpf.c >$W/$k; done; judge $T shared_plain_add.cocci 'shared-plain-add: & ?counts'; judge $T "shared_plain_add.cocci global" 'shared-plain-add: global total'
T=a-skeleton-is-configured-before-load; for k in hit clean; do coc skeleton_late_write cases/$T/$k.c >$W/$k; done; judge $T skeleton_late_write.cocci 'late-rodata: target_tgid'
T=a-bpf-record-is-defined-once; for k in hit clean; do DEF="-DRECORD=\"$k.h\" -Icases/$T" obj cases/$T/program.bpf.c $W/u/$k.o >$W/$k; done; judge $T bpf_record.h 'error: padding struct .*-Wpadded'
for k in hit clean; do cc -g -I. -Icases/$T cases/$T/$k-loader.c -o $W/u/$k-loader && ./record-layout.sh $W/u/clean.o $W/u/$k-loader >$W/$k 2>&1; done; judge $T record-layout.sh 'struct exec_event differs'
for k in hit clean; do coc value_after_delete cases/$T/$k-delete.bpf.c >$W/$k; done; judge $T value_after_delete.cocci "value-after-delete: "
T=a-kfunc-is-probed-on-the-running-kernel; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T object-gate.sh 'strong-ksym: bpf_rcu_read_lock'
T=a-kernel-field-is-read-through-core; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T object-gate.sh 'no-core: hit.bpf.c defines struct task_struct'
for k in hit clean; do coc raw_kernel_offset cases/$T/$k.bpf.c >$W/$k; done; judge $T raw_kernel_offset.cocci 'raw-offset'
T=a-kprobe-names-a-symbol-the-compiler-chose; for k in hit clean; do obj cases/$T/$k.bpf.c $W/u/$k.o >$W/$k; ./object-gate.sh --maps "${maps[@]}" -- $W/u/$k.o >>$W/$k 2>&1; done; judge $T "object-gate.sh --maps" 'probe-target: kprobe/blk_account_io_start: System.map\S+ has no'
T=a-bpf-program-lives-as-long-as-its-last-reference; for k in hit clean; do coc attach_without_link cases/$T/$k.c >$W/$k; done; judge $T attach_without_link.cocci 'attach-without-link'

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

echo "ebpf: $ok as named, $bad not"; [ $bad = 0 ]
