#!/bin/sh
# init-steps.sh MODULE.ko   Runs inside the VM. Fails each step of init in turn and compares the kernel before and after.
#   Build the module with init_step.h and -DINIT_STEP_TEST.          [R:init-unwinds-in-reverse-what-it-did]
#   0 every failure left nothing behind / 1 one did / 2 no step was reached
state() { cat /proc/devices /proc/misc /proc/interrupts 2>/dev/null | sed 's/  *[0-9][0-9]* / /g' | sort; ls /sys/class /sys/kernel/debug /sys/module /proc /sys/bus/*/drivers 2>/dev/null | grep -vE '^[0-9]+$'; }
m=$(basename "$1" .ko); n=0; bad=0; state >/tmp/before
while n=$((n+1)); do
	if insmod "$1" fail_at=$n 2>/tmp/err; then rmmod "$m"; break; fi
	state >/tmp/after; d=$(diff /tmp/before /tmp/after | grep -E '^([<>]|[+-][^+-])' | head -3 | tr '\n' ' ')
	[ -z "$d" ] || { echo "init-steps: step $n failed and left: $d"; bad=1; break; }
	[ $n -lt 64 ] || { echo "init-steps: 64 steps and init never succeeds: $(cat /tmp/err)"; exit 1; }
done
[ $n -gt 1 ] || { echo "init-steps: fail_at=1 did not fail: the module has no INIT_STEP"; exit 2; }
state >/tmp/after; d=$(diff /tmp/before /tmp/after | grep -E '^([<>]|[+-][^+-])' | head -3 | tr '\n' ' ')
[ $bad = 1 ] || [ -z "$d" ] || { echo "init-steps: load and unload left: $d"; bad=1; }
[ $bad = 1 ] || echo "init-steps: $((n-1)) steps unwound"
exit $bad
