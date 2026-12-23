+++
tag = "R:a-bpf-loader-holds-cap-bpf-not-root"
title = "A BPF loader holds CAP_BPF and the one capability its program type needs, never root"
error_class = "Running a BPF loader as root or with CAP_SYS_ADMIN because that is what made it load, so a compromise of the loader is a compromise of the host"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "Linux kernel kernel/bpf/syscall.c at master (bpf_token_capable checks for CAP_BPF, CAP_NET_ADMIN on networking program types, CAP_PERFMON on tracing types); include/uapi/linux/capability.h; LWN 965141, BPF token merged in the 6.9 merge window after the 6.8 attempt was reverted -- read 2026-12-21. The sysctl, the config and the capability numbers were read on this machine; no capability was granted; run as uid 1000 in virtual machines on kernels 6.1 and 7.0, 2026-12-23; extended from commits beyla 1d150a30, read 2026-12-23"
status = { kind = "partial", by = "pack-test:bpf_loader_guard.h", uncovered = "whether the loader includes the guard, and which other capabilities it holds", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. On WSL2 kernel 6.6.114, kernel.unprivileged_bpf_disabled reads 2 and the config has CONFIG_BPF_UNPRIV_DEFAULT_OFF=y. The 6.8 UAPI header defines CAP_PERFMON as 38 and CAP_BPF as 39. syscall.c asks for CAP_BPF to load, then CAP_NET_ADMIN or CAP_PERFMON by program type: loading needs no CAP_SYS_ADMIN, which syscall.c asks for only on commands such as opening another object by id."
+++

Since 5.8, loading a BPF program needs `CAP_BPF`, plus `CAP_PERFMON` for tracing or `CAP_NET_ADMIN`
for networking. Root grants those and everything else. A tracing program can read any kernel memory,
so even the narrow set is a grant over the whole host.

```ini
# systemd unit for a tracing loader; not run here
User=bpfloader
AmbientCapabilities=CAP_BPF CAP_PERFMON
CapabilityBoundingSet=CAP_BPF CAP_PERFMON
```

* **Grant `CAP_BPF` with `CAP_PERFMON` for tracing, or with `CAP_NET_ADMIN` for networking.** Grant
  neither `CAP_SYS_ADMIN` nor root.
* **Give the loader read access to tracefs if it attaches to `tracepoint/...`.** The attach reads the event's
  id from a file there, and the default is root only. `raw_tp`, `tp_btf`, fentry and kprobe attached
  with the two capabilities alone.
* **Treat that grant as read access to all kernel memory.** `bpf_probe_read_kernel` reads any
  address, so review the loader as you would a root process.
* **Grant nothing to a container that it can use on the host.** BPF has no namespace: a program
  loaded in a container sees the whole host. On 6.9 and later, a privileged parent can delegate a
  BPF token, limited to the commands and types the container needs.
* **Drop the capabilities after load.** The attached program and its links keep running without
  them.
* **Keep `kernel.unprivileged_bpf_disabled` at its default of 2**, or set it to 1.

Failure-mode check: **if this loader were compromised, what could it read, and on which host?**

The general rule is `[R:a-grant-is-derived-from-use]`. This one names the BPF capabilities it
derives.
