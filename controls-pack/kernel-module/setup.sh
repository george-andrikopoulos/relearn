#!/bin/bash
# setup.sh   Fetch and build what run.sh needs into $KERNEL_MODULE_DIR. 0 ready / 2 not
#   KERNEL_MODULE_DIR   a folder on a Linux file system, about 6 GB. Run the script again after a break: it goes on.
#   JOBS                of make, default 2     STEP   fetch, tools or build: only that part
# Then:  . "$KERNEL_MODULE_DIR/env"; ./run.sh        Nothing is installed: a missing tool is named and left to you.
set -u; cd "$(dirname "$0")" || exit 2; P=$PWD; J=-j${JOBS:-2}; no() { echo "setup: $*" >&2; exit 2; }
[ -n "${KERNEL_MODULE_DIR-}" ] || no "set KERNEL_MODULE_DIR to a folder of your own"
D=$KERNEL_MODULE_DIR; mkdir -p "$D" && D=$(cd "$D" && pwd) || no "cannot make $D"; cd "$D" || exit 2
miss=; while read -r t p; do command -v $t >/dev/null || miss="$miss $p"; done <<S
curl curl
git git
dpkg-deb dpkg
gcc gcc
make make
flex flex
bison bison
bc bc
xz xz-utils
zstd zstd
openssl openssl
clang-22 clang-22
ld.lld-22 lld-22
llvm-ar-22 llvm-22
spatch coccinelle
modinfo kmod
qemu-system-x86_64 qemu-system-x86
cpio cpio
busybox busybox-static
S
[ -r /usr/include/gelf.h ] || miss="$miss libelf-dev"; [ -r /usr/include/openssl/ssl.h ] || miss="$miss libssl-dev"
[ -z "$miss" ] || no "missing tools. On Ubuntu: apt install$miss"
once() { [ -e ".done-$1" ] || { "$1" && touch ".done-$1"; } || no "$1 stopped; run this again"; }
want() { case ${STEP:-$1} in $1) ;; *) return 1;; esac; }

fetch() {
	local n u s; mkdir -p dl
	while IFS=$'\t' read -r n u s; do
		case $n in ''|\#*) continue;; esac; [ -e dl/$n.ok ] && continue
		curl -fsSL --retry 5 -C - -o dl/$n "$u" || return 1
		echo "$s  dl/$n" | sha256sum -c --quiet || { rm -f dl/$n; return 1; }; touch dl/$n.ok
	done <"$P/setup/files.lock"
	mkdir -p src headers image && tar -xJf dl/linux.tar.xz -C src --strip-components=1 || return 1
	for n in old-all old sign-all sign; do dpkg-deb -x dl/$n.deb headers || return 1; done
	dpkg-deb --fsys-tarfile dl/image.deb | tar -x -C image --wildcards './boot/vmlinuz*' || return 1
	dpkg-deb --fsys-tarfile dl/modules.deb | tar -x -C image --strip-components=2 --wildcards '*/kernel/net/tls/tls.ko*' || return 1
	f=$(find image -name 'tls.ko*' | head -1); case $f in *.zst) zstd -dqf "$f" -o signed.ko;; *) cp "$f" signed.ko;; esac && rm -f dl/*.deb dl/*.xz
}
checker() { # NAME URL COMMIT
	[ -d $1 ] || { git init -q $1 && git -C $1 fetch -q --depth 1 "$2" "$3" && git -C $1 checkout -q FETCH_HEAD; } || return 1
	[ "$(git -C $1 rev-parse HEAD)" = "$3" ] || return 1
	make -C $1 $J $1 HAVE_SQLITE=no HAVE_LLVM=no HAVE_GTK=no >$1.log 2>&1 || { tail -5 $1.log >&2; return 1; }
}
sparse() { checker sparse https://git.kernel.org/pub/scm/devel/sparse/sparse.git 56b9aef7e92602dceb11a8d9e4f17026405edb79; }
smatch() { checker smatch https://github.com/error27/smatch 5189e3fb018b783a26dcb45c02c114c1d1aad290; }
config() { # one source tree, two outputs: gcc with the checkers on, and clang 22 for context analysis
	mkdir -p debug clang; make -C src O=$D/debug x86_64_defconfig >config.log 2>&1 &&
	(cd debug && ../src/scripts/kconfig/merge_config.sh -m -O . .config "$P/setup/debug.fragment") >>config.log 2>&1 && make -C src O=$D/debug olddefconfig >>config.log 2>&1 || return 1
	while read -r l; do case $l in CONFIG_*=y) grep -qx "$l" debug/.config || { echo "setup: the tree dropped $l" >&2; return 1; };; esac; done <"$P/setup/debug.fragment"
	make -C src O=$D/clang LLVM=-22 x86_64_defconfig >>config.log 2>&1 && make -C src O=$D/clang LLVM=-22 $J modules_prepare >clang.log 2>&1 || return 1
	ln -sfn "$D/src/scripts/coccinelle" debug/scripts/coccinelle
}
build() { make -C src O=$D/debug $J bzImage modules >build.log 2>&1 && [ -s debug/Module.symvers ]; }

want fetch && once fetch
want tools && { once sparse; once smatch; once config; }
want build && once build
H=$D/headers/usr/src
{ echo "export KDEBUG='$D/debug' KCLANG='$D/clang' KOLD='$H/linux-headers-6.1.0-060100-generic' KSIGN='$H/linux-headers-7.0.0-56-generic'"
  echo "export KENFORCE='$D/image/boot/vmlinuz-7.0.0-56-generic' SIGNED_KO='$D/signed.ko' SPARSE='$D/sparse/sparse' SMATCH='$D/smatch/smatch'"; } >env
for s in fetch sparse smatch config build; do [ -e .done-$s ] || no "not ready: $s is still to do"; done
echo "kernel-module setup: ready in $D, $(du -sh "$D" | cut -f1)"
