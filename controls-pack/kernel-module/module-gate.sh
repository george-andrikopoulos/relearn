#!/bin/bash
# module-gate.sh MODULE.ko --target TREE [--source DIR] [--signed]   Reads the built module; loads nothing.
#   0 clean / 1 a finding / 2 could not check.   TREE is the headers or source tree of the kernel that will load it.
# vermagic, crc    built by another kernel's tree              [R:a-module-is-built-by-its-target-kernels-tree]
# licence          MODULE_LICENSE and the SPDX lines disagree   [R:a-gpl-only-symbol-needs-a-gpl-module]
# unpaired         a start in the module with no matching stop  [R:exit-waits-for-everything-init-started]
# unsigned         no signature at the end of the file          [R:a-module-is-signed-for-the-kernel-that-enforces-it]
set -u
ko=${1-}; shift; tree=; src=; signed=
while [ $# -gt 0 ]; do case $1 in --target) tree=$2; shift 2;; --source) src=$2; shift 2;; --signed) signed=1; shift;; *) echo "module-gate: $1?" >&2; exit 2;; esac; done
for t in modinfo nm; do command -v $t >/dev/null || { echo "module-gate: $t is missing" >&2; exit 2; }; done
[ -r "$ko" ] && [ -r "$tree/include/config/kernel.release" ] || { echo "module-gate: need a module and a built kernel tree" >&2; exit 2; }
bad=0; n=$(basename "$ko"); say() { echo "$n: $1"; bad=1; }
want=$(cat "$tree/include/config/kernel.release"); have=$(modinfo -F vermagic "$ko" | cut -d' ' -f1)
[ "$have" = "$want" ] || say "vermagic: built for $have, the target is $want"
if grep -q '^CONFIG_MODVERSIONS=y' "$tree/include/config/auto.conf"; then
	crc=$(modprobe --dump-modversions "$ko") || { echo "module-gate: $n carries no symbol versions" >&2; exit 2; }
	d=$(awk 'NR==FNR{c[$2]=$1; next} {v=$1; sub(/^0x0*/,"0x",v); w=c[$2]; sub(/^0x0*/,"0x",w); if(w!="" && w!=v) print $2}' "$tree/Module.symvers" <(echo "$crc") | head -3 | tr '\n' ' ')
	[ -z "$d" ] || say "crc: another version of $d"
fi
lic=$(modinfo -F license "$ko")
if [ -n "$src" ]; then
	while read -r id; do case $id:$lic in *GPL-2.0*:*GPL*|*MIT*:*MIT*|*BSD*:*BSD*|*MPL*:*MPL*) ;; *) say "licence: MODULE_LICENSE is \"$lic\", and a source file says $id";; esac
	done < <(grep -rhoP 'SPDX-License-Identifier:\s*\K[^*]+' "$src" --include='*.c' --include='*.h' --exclude='*.mod.c' | sed 's/ *$//' | sort -u)
	grep -rq 'SPDX-License-Identifier' "$src" --include='*.c' --exclude='*.mod.c' || say "licence: no source file has an SPDX line to compare with \"$lic\""
fi
u=$(nm -u "$ko" | awk '{print $2}'); has() { grep -qE "^($1)\$" <<<"$u"; }
pair() { has "$1" && ! has "$2" && say "unpaired: calls $3 and never $4"; }
pair 'call_rcu|call_rcu_hurry' 'rcu_barrier' 'call_rcu()' 'rcu_barrier()'
pair 'call_srcu' 'srcu_barrier' 'call_srcu()' 'srcu_barrier()'
pair 'init_timer_key|timer_init_key' '(timer_delete_sync|timer_shutdown_sync|del_timer_sync|timer_delete_sync_try|try_to_del_timer_sync)' 'timer_setup()' 'timer_shutdown_sync()'
pair 'hrtimer_init|hrtimer_setup' 'hrtimer_cancel' 'hrtimer_setup()' 'hrtimer_cancel()'
pair 'queue_work_on|queue_delayed_work_on|mod_delayed_work_on' '(cancel_work_sync|cancel_delayed_work_sync|flush_work|flush_delayed_work|destroy_workqueue|disable_work_sync|disable_delayed_work_sync|__flush_workqueue)' 'schedule_work()' 'cancel_work_sync()'
pair 'kthread_create_on_node|kthread_create_on_cpu' '(kthread_stop|kthread_stop_put|kthread_destroy_worker)' 'kthread_run()' 'kthread_stop()'
pair 'request_threaded_irq' 'free_irq' 'request_irq()' 'free_irq()'
pair 'tasklet_init|tasklet_setup' 'tasklet_kill' 'tasklet_setup()' 'tasklet_kill()'
pair 'alloc_chrdev_region|register_chrdev_region' 'unregister_chrdev_region' 'alloc_chrdev_region()' 'unregister_chrdev_region()'
pair 'class_create|class_register' '(class_destroy|class_unregister)' 'class_create()' 'class_destroy()'
pair 'device_create' '(device_destroy|device_unregister)' 'device_create()' 'device_destroy()'
pair 'misc_register' 'misc_deregister' 'misc_register()' 'misc_deregister()'
pair 'debugfs_create_dir|debugfs_create_file_full|debugfs_create_file' '(debugfs_remove|debugfs_lookup_and_remove)' 'debugfs_create_dir()' 'debugfs_remove()'
if [ -n "$signed" ]; then tail -c 28 "$ko" | grep -aq '~Module signature appended~' || say "unsigned: no signature is appended"; fi
exit $bad
