#!/bin/bash
# debug-kernel-gate.sh CONFIG BOOTLOG   Did the module's test run where the checkers were on, and did they stay quiet?
#   0 yes / 1 no / 2 could not check          [R:a-module-is-tested-on-a-debug-kernel]
# CONFIG is the .config of the kernel that ran. BOOTLOG is the console or dmesg of the run. End the run's script with
#   echo "TAINTED $(cat /proc/sys/kernel/tainted)"; awk '/debug_locks/{print "LOCKDEP", $2}' /proc/lockdep_stats
set -u
[ -r "${1-}" ] && [ -r "${2-}" ] || { echo "usage: debug-kernel-gate.sh CONFIG BOOTLOG" >&2; exit 2; }
bad=0; for o in PROVE_LOCKING DEBUG_ATOMIC_SLEEP KASAN DEBUG_KMEMLEAK; do grep -q "^CONFIG_$o=y" "$1" || { echo "debug-kernel: CONFIG_$o is off in the kernel that ran the test"; bad=1; }; done
r=$(grep -aoE 'BUG:.*|WARNING:.*|KASAN:.*|INFO: (task|rcu|possible|suspicious).*|possible .*(deadlock|recursive|inversion).*|inconsistent lock state|kmemleak: [0-9]+ new.*|Oops.*|general protection fault.*' "$2" | sort -u | head -5)
[ -z "$r" ] || { echo "$r" | sed 's/^/debug-kernel: report: /'; bad=1; }
grep -aqE '^TAINTED [0-9]+' "$2" && grep -aqE '^LOCKDEP [01]' "$2" || { echo "debug-kernel: the log has no TAINTED and LOCKDEP line, so nobody knows that the checkers were still on" >&2; [ $bad = 1 ] || exit 2; }
t=$(grep -aoP '^TAINTED \K\d+' "$2" | tail -1); [ $(( ${t:-0} & ~12288 )) = 0 ] || { echo "debug-kernel: tainted $t"; bad=1; }   # 12288: out-of-tree and unsigned
! grep -aqx 'LOCKDEP 0' "$2" || { echo "debug-kernel: lockdep had turned itself off before the run ended"; bad=1; }
exit $bad
