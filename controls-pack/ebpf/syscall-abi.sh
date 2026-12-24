#!/bin/bash
# syscall-abi.sh FILE.c...   Does each file that looks at system-call numbers also ask for the ABI of the call?
#   0 yes / 1 no / 2 could not check        [R:a-syscall-number-needs-its-abi]
# A BPF program on raw_syscalls or sys_enter, and a classic seccomp filter written by hand. Comments are not read.
set -u; [ $# -gt 0 ] || { echo "usage: syscall-abi.sh FILE.c..." >&2; exit 2; }; bad=0
for f; do
	[ -r "$f" ] || { echo "syscall-abi: cannot read $f" >&2; exit 2; }
	t=$(perl -0777 -pe 's{/\*.*?\*/|//[^\n]*}{my $c = $&; $c =~ s/[^\n]//g; $c}gse' "$f"); at() { grep -nm1 -E "$1" <<<"$t" | cut -d: -f1; }
	if l=$(at 'SEC\("\??(raw_tp|raw_tracepoint|tp_btf|tp|tracepoint)/(raw_syscalls/)?sys_(enter|exit)"\)') && [ -n "$l" ]; then
		perl -0777 -ne 'exit !(/args\s*\[\s*1\s*\]|->\s*id\b|orig_ax|syscallno/ or (/BPF_PROG\([^)]*\b(?:long|int)\s+(id|nr|sysno|syscall_id|syscall_nr)\s*\)(.*)/s and $2 =~ /\b\Q$1\E\b/))' <<<"$t" && ! grep -qiE 'compat|abi_nr|TIF_32BIT|thread_info' <<<"$t" &&
			{ echo "$f:$l: syscall-abi: reads the number of every system call and never asks whether the call was a 32-bit one"; bad=1; }
	fi
	if l=$(at 'seccomp_data\s*,\s*nr\b') && [ -n "$l" ]; then
		grep -qE 'seccomp_data\s*,\s*arch\b' <<<"$t" || { echo "$f:$l: syscall-abi: a seccomp filter tests nr and never arch"; bad=1; }
		grep -qE 'AUDIT_ARCH_X86_64|__x86_64__' <<<"$t" && ! grep -qiE '0x40000000|X32_SYSCALL_BIT' <<<"$t" &&
			{ echo "$f:$l: syscall-abi: a seccomp filter for x86-64 lets the x32 numbers from 0x40000000 through its list"; bad=1; }
	fi
done
exit $bad
