#!/bin/bash
# vm-run.sh KERNEL DIR SCRIPT [SECONDS] [KERNEL-ARGS]   Boot KERNEL in qemu, with DIR at /t, and run SCRIPT as root.
# Prints what SCRIPT printed. 0 it reached the end / 2 the VM did not boot or did not finish.
# Needs qemu-system-x86_64, a static busybox at $BUSYBOX and cpio. Nothing is loaded into the host's kernel.
set -u
K=$1; D=$2; S=$3; T=${4:-120}; B=${BUSYBOX:-/bin/busybox}
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; R=$W/r; mkdir -p $R/{bin,proc,sys,dev,tmp,t,etc,root}
cp "$B" $R/bin/busybox; for a in $("$B" --list | grep -vx busybox); do ln -s busybox $R/bin/$a; done; cp -rL "$D"/. $R/t/
{ echo '#!/bin/sh
export PATH=/bin
mount -t proc p /proc; mount -t sysfs s /sys; mount -t devtmpfs d /dev
mount -t bpf b /sys/fs/bpf; mount -t debugfs d /sys/kernel/debug; mount -t tracefs t /sys/kernel/tracing 2>/dev/null
ip link set lo up; cd /t
echo ==BEGIN $(uname -r)'; cat "$S"; echo '
echo; echo ==END; sync; reboot -f'; } >$R/init; chmod 755 $R/init $R
(cd $R && find . | cpio -o -H newc 2>/dev/null | gzip -1) >$W/i.gz
accel=(-accel tcg -cpu max); [ -w /dev/kvm ] && accel=(-accel kvm -cpu host)
timeout "$T" qemu-system-x86_64 "${accel[@]}" -smp "${SMP:-4}" -m "${MEM:-2048}" -nographic -no-reboot -kernel "$K" \
	-initrd $W/i.gz -append "console=ttyS0 panic=-1 quiet loglevel=1 ${5-}" 2>&1 </dev/null | tr -d '\r' | sed 's/^.*==BEGIN/==BEGIN/' >$W/out
sed -n '/==BEGIN/,/==END/p' $W/out | grep -vE '^==END'
grep -q '^==END' $W/out || { echo "vm-run: $(basename "$K") did not reach the end" >&2; tail -3 $W/out >&2; exit 2; }
