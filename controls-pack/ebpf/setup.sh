#!/bin/bash
# setup.sh   Fetch the kernels of kernels.lock into $EBPF_KERNELS_DIR, for run.sh. 0 ready / 2 not
#   EBPF_KERNELS_DIR   a folder on a Linux file system. About 850 MB are fetched, and 150 MB kept. Run it again after a break.
# Then:  . "$EBPF_KERNELS_DIR/env"; ./run.sh        Nothing is installed: a missing tool is named and left to you.
set -u; cd "$(dirname "$0")" || exit 2; no() { echo "setup: $*" >&2; exit 2; }
[ -n "${EBPF_KERNELS_DIR-}" ] || no "set EBPF_KERNELS_DIR to a folder of your own"
D=$EBPF_KERNELS_DIR; mkdir -p "$D" && D=$(cd "$D" && pwd) || no "cannot make $D"; list=$D/kernels.tsv; : >"$list.new"
miss=; while read -r t p; do command -v $t >/dev/null || miss="$miss $p"; done <<S
curl curl
dpkg-deb dpkg
clang clang
llvm-readelf llvm
cc gcc
python3 python3
perl perl
spatch coccinelle
bpftool bpftool
pahole pahole
qemu-system-x86_64 qemu-system-x86
cpio cpio
busybox busybox-static
S
[ -r /usr/include/bpf/libbpf.h ] || miss="$miss libbpf-dev"
[ -z "$miss" ] || no "missing tools. On Ubuntu: apt install$miss"
while IFS=$'\t' read -r name url sum; do
	case $name in ''|\#*) continue;; esac
	k=$D/$name; f=$k/${url##*/}; mkdir -p $k
	if [ ! -e "$f.done" ]; then
		curl -fsSL --retry 5 -C - -o "$f" "$url" || no "$url did not arrive; run this again"
		echo "$sum  $f" | sha256sum -c --quiet || { rm -f "$f"; no "$f has another checksum than kernels.lock"; }
		dpkg-deb --fsys-tarfile "$f" | tar -x -C $k --wildcards './boot/vmlinuz*' './boot/System.map*' 2>/dev/null   # each package holds one of the two
		rm -f "$f"; touch "$f.done"
	fi
	case $url in *linux-modules-*) i=$(ls $k/boot/vmlinuz-*) && m=$(ls $k/boot/System.map-*) || no "$name has no image or no System.map"
		printf '%s\t%s\t%s\n' "$name" "$i" "$m" >>"$list.new"; echo "$name ready";; esac
done <kernels.lock
# ast-grep, for the loaders in Go
A=0.51.4; G=$D/ast-grep-$A
if [ ! -x $G/ast-grep ]; then
	mkdir -p $G && curl -fsSL --retry 5 -o $G/a.zip https://github.com/ast-grep/ast-grep/releases/download/$A/app-x86_64-unknown-linux-gnu.zip || no "ast-grep did not arrive; run this again"
	echo "d45e3e09868fe7feda84a8d3ea507529c651b5a251e4a39b628a4030180b02e1  $G/a.zip" | sha256sum -c --quiet || { rm -f $G/a.zip; no "ast-grep has another checksum"; }
	python3 -m zipfile -e $G/a.zip $G && chmod 755 $G/ast-grep && rm -f $G/a.zip || no "ast-grep was not unpacked"
fi
$G/ast-grep --version >/dev/null || no "ast-grep does not run here"
mv "$list.new" "$list"; echo "export BPF_KERNELS='$list' AST_GREP='$G/ast-grep'" >"$D/env"
echo "ebpf setup: $(wc -l <"$list") kernels in $D, $(du -sh "$D" | cut -f1)"
