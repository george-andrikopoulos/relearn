#!/bin/bash
# load-matrix.sh KERNELS OBJ...   Load every object on every kernel in the list, each in its own VM.
#   KERNELS: a file, one `name<TAB>vmlinuz` a line. Commit it: it is the list of kernels the product supports.
#   0 every object loads everywhere / 1 one does not / 2 a kernel was not tried, which is never a pass
# [R:a-bpf-program-loads-on-every-kernel-it-ships-to] [R:a-bounds-check-is-on-the-register-it-guards]
# INSN_BUDGET (default 800000) is compared with the instructions the verifier processed; the limit is 1000000.
set -u
here=$(cd "$(dirname "$0")" && pwd); list=$1; shift
[ -s "$list" ] || { echo "load-matrix: no kernel list" >&2; exit 2; }
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; mkdir $D/t; cp "$@" $D/t/
cc -static -O1 -o $D/t/bpf_matrix "$here/bpf_matrix.c" -lbpf -lelf -lz -lzstd || { echo "load-matrix: the loader did not build" >&2; exit 2; }
echo "/t/bpf_matrix ${MATRIX_ARGS-} /t/*.o" >$D/s
rc=0; tried=0
while IFS=$'\t' read -r name image; do
	[ -n "$name" ] || continue
	"$here/vm-run.sh" "$image" $D/t $D/s 120 >$D/out 2>$D/err </dev/null || { echo "$name NOT-TRIED $(tail -1 $D/err)"; rc=2; continue; }
	n=$(grep -c '^LOAD' $D/out); [ "$n" = $# ] || { echo "$name NOT-TRIED: $n of $# objects reported"; rc=2; continue; }
	tried=$((tried+1)); awk -v k="$name" -v b="${INSN_BUDGET:-800000}" '/^(LOAD|ATTACH|PERCPU)/{print k, $0} /^INSNS/{if($4>b) print k, "OVER-BUDGET", $0}' $D/out
	[ $rc = 2 ] || ! awk -v b="${INSN_BUDGET:-800000}" '/^LOAD .* REJECT|^ATTACH|^PERCPU/{f=1} /^INSNS/&&$4>b{f=1} END{exit !f}' $D/out || rc=1
done <"$list"
echo "load-matrix: $# objects on $tried kernels"; [ $tried -gt 0 ] || rc=2
exit $rc
