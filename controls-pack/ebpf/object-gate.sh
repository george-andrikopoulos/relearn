#!/bin/bash
# object-gate.sh [--maps FILE...] -- OBJ...   Reads built BPF objects; loads nothing.
#   0 clean / 1 a finding / 2 could not check
# strong-ksym    a kfunc or ksym that is not weak fails the load of the whole object [R:a-kfunc-is-probed-on-the-running-kernel]
# probe-target   the function a kprobe or fentry names is not in a listed System.map [R:a-kprobe-names-a-symbol-the-compiler-chose]
# kernel-header  the object was compiled with a kernel-internal header; needs OBJ.d from -MD
# no-core        a kernel type defined here without preserve_access_index; needs OBJ.d, KERNEL_TYPES replaces the list [R:a-kernel-field-is-read-through-core]
set -u
maps=(); while [ $# -gt 0 ]; do case $1 in --maps) shift; while [ $# -gt 0 ] && [ "$1" != -- ]; do maps+=("$1"); shift; done;; --) shift; break;; *) break;; esac; done
[ $# -gt 0 ] || { echo "object-gate: no object given" >&2; exit 2; }
for t in llvm-readelf bpftool perl; do command -v $t >/dev/null || { echo "object-gate: $t is missing" >&2; exit 2; }; done
bad=0; say() { echo "$1"; bad=1; }
for o; do
	[ -r "$o" ] || { echo "object-gate: cannot read $o" >&2; exit 2; }
	n=$(basename "$o"); btf=$(bpftool btf dump file "$o" 2>/dev/null) || { echo "object-gate: $n carries no BTF; build with -g" >&2; exit 2; }
	kconfig=$(awk "/DATASEC '\\.kconfig'/{k=1;next} /^\\[/{k=0} k" <<<"$btf" | grep -oP "VAR '\K[^']+")
	while read -r s; do
		grep -qxF -- "$s" <<<"$kconfig" || say "$n: strong-ksym: $s is not __weak; one kernel without it refuses the whole object"
	done < <(llvm-readelf -sW "$o" | awk '$5=="GLOBAL" && $7=="UND" && $8!="" {print $8}' | sort -u)
	while read -r sec; do
		f=${sec#*/}; f=${f%%+*}
		for m in ${maps[@]+"${maps[@]}"}; do
			[ -r "$m" ] || { echo "object-gate: cannot read $m" >&2; exit 2; }
			if ! grep -qE " [tTwW] $f\$" "$m"; then
				say "$n: probe-target: $sec: $(basename "$m") has no $f$(grep -oE " $f\.[a-z]+[.0-9a-z]*\$" "$m" | sort -u | tr '\n' ' ' | sed 's/^/, only/')"
			elif grep -qE " $f\.(isra|constprop|part)\." "$m"; then
				say "$n: probe-target: $sec: $(basename "$m") also has a compiler's copy of $f that this probe misses"
			fi
		done
	done < <(llvm-readelf -SW "$o" | grep -oE ' \??(kprobe|kretprobe|fentry|fexit|fmod_ret)/[A-Za-z0-9_+]+' | tr -d ' ?' | sort -u)
	if [ -r "$o.d" ]; then
		h=$(tr -d '\\\n' <"$o.d" | tr ' ' '\n' | grep -E '/include/linux/(compiler_types|kconfig|sched|kernel|module)\.h$' | grep -vE '/uapi/|^/usr/include/linux/' | head -1)
		[ -z "$h" ] || say "$n: kernel-header: compiled with the build host's $(basename "$h"); its offsets are that kernel's"
	fi
	if [ -r "$o.d" ]; then
		while read -r src; do
			for s in $(perl -0777 -ne 'next if /clang attribute push.*preserve_access_index/s;
				while (/\bstruct\s+(\w+)\s*(\{(?:[^{}]++|(?2))*\})([^;]*);/g) { print "$1\n" unless $3 =~ /preserve_access_index/ or $1 =~ /___/ }' "$src"); do
				grep -qxE "${KERNEL_TYPES:-task_struct|mm_struct|vm_area_struct|file|path|inode|dentry|super_block|cred|sock|sock_common|sk_buff|net_device|linux_binprm|request|bio|gendisk|rq|cgroup|css_set|pid|nsproxy}" <<<"$s" &&
					say "$n: no-core: $(basename "$src") defines struct $s without preserve_access_index"
			done
		done < <(tr -d '\\\n' <"$o.d" | tr ' ' '\n' | grep -E '\.[ch]$' | grep -vE '^/usr/|vmlinux[^/]*\.h$')
	fi
done
exit $bad
