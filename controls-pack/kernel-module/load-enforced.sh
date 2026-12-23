#!/bin/bash
# load-enforced.sh VMLINUZ MODULE.ko   Load the shipped file in a VM whose kernel refuses what it cannot verify.
#   0 it loads / 1 it is refused / 2 the VM did not run     [R:a-module-is-signed-for-the-kernel-that-enforces-it]
set -u
here=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; mkdir $D/t; cp "$2" $D/t/m.ko || exit 2
echo 'cat /sys/module/module/parameters/sig_enforce; insmod /t/m.ko 2>&1 && echo LOADED' >$D/s
"$here/vm-run.sh" "$1" $D/t $D/s 120 module.sig_enforce=1 >$D/out || exit 2
grep -qx Y $D/out || { echo "load-enforced: this kernel does not enforce signatures" >&2; exit 2; }
grep -qx LOADED $D/out || { echo "load-enforced: $(grep -m1 insmod $D/out)"; exit 1; }
