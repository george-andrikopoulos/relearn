+++
tag = "R:a-packet-header-may-not-be-in-the-linear-part"
title = "Pull the headers into the linear part before you read a packet directly"
error_class = "Dropping, passing or skipping a packet when data plus the header length is beyond data_end, as if the packet were short, although the kernel has only kept those bytes in another fragment"
home = { kind = "domain", name = "ebpf" }
created = "2026-12-23"
origin = "codified"
source = "Commits cilium 53e0819091, 2876483d2d; calico aa3ea6436; katran 60e1b473; ovs e289f5e03, 10173ceaa, diffs read; cilium 2960b5f56a, afaa82e9f1, calico fc5879697 and ovs f1112037d, messages read -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:linear_part.c + lint:short_packet.cocci + lint:stale_header.cocci", uncovered = "whether a helper of the project moves the packet, or an XDP program meets headers in a fragment", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. Cilium, Calico and Katran had each treated a header outside the linear part as a bad packet. The lengths were measured at tcx egress in virtual machines on kernels 6.6 and 7.0."
+++

`data` to `data_end` is the linear part of the packet and not the packet. The rest is in fragments. How much is
linear depends on the sender, the driver and the offload, so your test traffic may never show it.

```c
if (data + 54 > data_end) {                          /* not linear, and perhaps not short */
        if (skb->len < 54)
                return TCX_NEXT;                     /* really short: ARP, or a small UDP packet */
        if (bpf_skb_pull_data(skb, 54))
                return TCX_DROP;
        data = (void *)(long)skb->data;              /* every old pointer is dead */
        data_end = (void *)(long)skb->data_end;
        if (data + 54 > data_end)
                return TCX_DROP;
}
```

```text
at tcx egress, kernels 6.6 and 7.0   length   linear   after bpf_skb_pull_data(skb, 54)
UDP send                                600      600      600
AF_PACKET send through a TX ring        600       14       54
TCP send of 1000 bytes                 1066       66       66        headers only, no payload
```

* **Compare with `skb->len` to learn whether the packet is short.** Compare with `data_end` only to learn
  whether you may read directly.
* **Short is not broken.** 54 bytes are Ethernet, IPv4 and TCP. An ARP request has 42, and so has an empty UDP
  packet. A program that drops all below 54 cuts off the network. Read the protocol first, then its header.
* **Pull what you will read, once, near the start.** For a few bytes `bpf_skb_load_bytes` does it with no pull.
* **Make every pointer again after a pull**, or after any helper that changes the packet. The verifier insists
  on it in BPF. In a kernel module `pskb_may_pull` does the same thing, and nobody insists: Open vSwitch had
  kept old header pointers in two places.
* **Pull the whole length when a UDP packet may come from GRO.** Calico saw a partial pull crash a kernel.
* **XDP has no `skb`.** With multi-buffer XDP the rest is behind `bpf_xdp_load_bytes`. This was not run.
* **Test with a sender that leaves only the Ethernet header linear**: `AF_PACKET` with a TX ring does so.

Failure-mode check: **when this test fails, is the packet short, or are its bytes only somewhere else?**

What the verifier wants from the test itself is `[R:a-bounds-check-is-on-the-register-it-guards]`.
