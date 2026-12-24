#!/bin/bash
# on-last-cpu.sh COMMAND...   Run a test suite where the count of CPUs is 1 and the CPU number is the highest one.
#   its own status / 2 this machine has one CPU, or no taskset          [R:a-cpu-number-is-not-below-the-cpu-count]
# A table sized by nproc, by available_parallelism or by the allowed set has one slot, and the index is past its end.
set -u; command -v taskset >/dev/null || { echo "on-last-cpu: taskset is missing" >&2; exit 2; }
last=$(sed -n 's/^Cpus_allowed_list:\s*\(.*[,-]\)\{0,1\}\([0-9]*\)$/\2/p' /proc/self/status)
[ "${last:-0}" -gt 0 ] || { echo "on-last-cpu: only CPU 0 is allowed here, so nothing can be shown" >&2; exit 2; }
exec taskset -c "$last" "$@"
