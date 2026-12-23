+++
tag = "R:a-bpf-program-lives-as-long-as-its-last-reference"
title = "A BPF program stays attached as long as its last reference, so its lifetime is chosen"
error_class = "Leaving a program's lifetime to whichever reference happens to hold it, so that it detaches when the loader exits, or stays attached after the service that owned it is removed"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-21"
origin = "codified"
source = "libbpf src/libbpf.h at master (bpf_link__pin, bpf_link__unpin: 'decrements link's in-kernel reference count'; bpf_program__attach_xdp beside the netlink bpf_xdp_attach) -- read 2026-12-21. The bpffs mount was checked on this machine; nothing was attached or pinned"
status = { kind = "partial", by = "pack-test:bpf_leftovers.c + lint:attach_without_link.cocci", uncovered = "whether a pinned link is removed with its service, on a path no test stops", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the eBPF set. A link attach ends with the last reference to the link: the loader's file descriptor or a pin in bpffs. A netlink XDP or tc attach is held by the interface and outlives the loader. On this WSL2 VM no bpffs is mounted, so a pin under /sys/fs/bpf fails until one is."
+++

The kernel keeps a program attached while something refers to it. With a `bpf_link`, that is the
loader's file descriptor or a pin. With a legacy netlink attach, it is the interface itself. One
detaches when a process crashes. The other survives an uninstall.

```c
struct bpf_link *l = bpf_program__attach(skel->progs.on_exec);
/* attached until the last reference to l goes: this fd, or a pin */
bpf_link__pin(l, "/sys/fs/bpf/acme/on_exec");   /* now it outlives the loader */
```

* **Attach through a `bpf_link`**, with `bpf_program__attach_xdp` and its kin rather than the
  netlink calls. A link ends with its last reference.
* **Pin only what must outlive the loader**, under one bpffs directory per service, and unpin it
  when the service is stopped for good.
* **Mount bpffs before you pin.** Most systemd hosts mount it at `/sys/fs/bpf`, but a container or
  a minimal VM may not.
* **Compare `bpftool link show` and `bpftool prog show` with what the service expects** at start
  and after uninstall. A program left attached keeps costing on every event.

Failure-mode check: **after this service is stopped or removed, which of its programs are still
attached, and what removes them?**

The owner type for the file descriptor itself is `[R:a-handle-closes-itself]`.
