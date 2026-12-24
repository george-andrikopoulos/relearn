+++
tag = "R:jiffies-are-compared-with-time-after"
title = "Compare jiffies with time_after, and keep zero out of it"
error_class = "Comparing two jiffies values with < or >, or using 0 to mean never, so the test is wrong when the counter wraps, which on a 32-bit kernel first happens five minutes after boot"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits zfs 0b75bdb36; lustre bd1808a3a; ovs 4029c0435; wireguard-linux-compat 66e170c, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "type:jiffies_stamp.h + lint:jiffies_compare.cocci", uncovered = "whether a time stored in another file, or cut to 32 bits, is compared across the wrap", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Four modules had compared jiffies directly or had used 0 as an unset time. The values were printed by a KUnit test on User Mode Linux and on an i386 kernel, both 7.0.14."
+++

The kernel starts `jiffies` five minutes before it wraps as a 32-bit number, so that this mistake shows itself.
On a 64-bit kernel it does not show, unless the value is kept in 32 bits.

```c
if (jiffies > deadline)                                 /* wrong across the wrap */
if (time_after(jiffies, deadline))                      /* compares the signed difference */
```

```text
KUnit, 7.0.14                                    64-bit, HZ 100     i386, HZ 250
jiffies soon after boot                          ffff8ad0           fffedb50
time_after(jiffies, 0)                           1                  0     so 0 is in the future, not "never"
start 50 ticks before the wrap, deadline 50 after:
  deadline > start                               0                  0
  time_after(deadline, start)                    1                  1
```

* **Use `time_after`, `time_before` and `time_after_eq`** for every comparison.
* **Keep "never" in a flag of its own**, or test it first. Open vSwitch took 0 as a very old time, and for the
  first five minutes it was not. WireGuard had the same fault.
* **Use `time_after32` for a stamp kept in a `u32`.** It wraps on a 64-bit kernel too: at HZ 1000 every 50 days.
* **Use `get_jiffies_64` for a time that may be long ago.** `time_after` is right only within half the range,
  which is 25 days at HZ 1000 in 32 bits.
* **Convert with `msecs_to_jiffies`.** A bare number is a different time on each `HZ`.
* **Use `ktime_get_boottime` when the time in suspend counts.** jiffies stand still there.
* **Run the tests on a 32-bit kernel**: `kunit.py run --arch=i386`. With the build it took 204 s in QEMU.

Failure-mode check: **what does this comparison say in the first five minutes on a 32-bit machine?**

A value that stands for "absent" is `[R:no-sentinel-values]`.
