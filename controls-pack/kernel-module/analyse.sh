#!/bin/bash
# analyse.sh TREE MODULE-DIR   sparse, smatch and the Coccinelle rules over an out-of-tree module.
#   0 clean / 1 a finding / 2 a checker did not run, which the kernel's own build reports with status 0
# SPARSE and SMATCH name the binaries. Distribution packages of sparse are often refused by a new tree.
set -u
here=$(cd "$(dirname "$0")" && pwd); tree=$1; dir=$(cd "$2" && pwd); S=${SPARSE:-sparse}; M=${SMATCH:-smatch}
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; rc=0
command -v "$S" >/dev/null && command -v "$M" >/dev/null && command -v spatch >/dev/null || { echo "analyse: sparse, smatch or spatch is missing" >&2; exit 2; }
# the canary: a mistake sparse must report. Silence means that the tree refused it
mkdir $W/canary; printf 'obj-m := canary.o\n' >$W/canary/Kbuild
printf '#include <linux/module.h>\nint canary(int __user *p); int canary(int __user *p) { return *p; }\nMODULE_LICENSE("GPL"); MODULE_DESCRIPTION("x");\n' >$W/canary/canary.c
make -C "$tree" M=$W/canary C=2 CHECK="$S" modules >$W/canary.log 2>&1
grep -q 'canary.c:.*noderef' $W/canary.log || { echo "analyse: $S did not report the canary: $(grep -m1 -iE 'sparse|error' $W/canary.log)" >&2; exit 2; }
build() { make -C "$tree" M="$dir" clean >/dev/null 2>&1; make -C "$tree" M="$dir" C=2 CHECK="$1" modules >"$2" 2>&1 || { echo "analyse: the module does not build" >&2; grep -m3 error "$2" >&2; exit 2; }; }
build "$S -Wcontext" $W/sparse; build "$M -p=kernel" $W/smatch; make -C "$tree" M="$dir" clean >/dev/null 2>&1
b=$(for f in "$dir"/*.c; do basename "$f"; done | grep -v '\.mod\.c$' | paste -sd'|')
{ grep -E "($b):[0-9]+:[0-9]+: (warning|error)" $W/sparse | sed 's/^/sparse: /'
  grep -E "($b):[0-9]+ .*(warn|error):" $W/smatch | sed 's/^/smatch: /'
  for c in "$here"/cocci/*.cocci; do for f in "$dir"/*.c; do case $f in *.mod.c) continue;; esac
	spatch -D report --very-quiet --cocci-file "$c" "$f" 2>$W/err || { echo "analyse: $(basename "$c") did not run: $(tail -1 $W/err)" >&2; echo broken >$W/broken; }; done; done
} | sed "s#$dir/##g; s#$PWD/##g" | sort -u >$W/all
[ ! -e $W/broken ] || exit 2
cat $W/all; [ ! -s $W/all ]
