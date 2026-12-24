// [R:a-packet-header-may-not-be-in-the-linear-part] a header pointer used after a call that may move the packet. The
// verifier refuses this in a BPF program; in a kernel module nothing does.
virtual report
@r exists@
local idexpression h; expression skb, a; type T; identifier f, fn; position p, q;
@@
(
 h = \(ip_hdr\|ipv6_hdr\|tcp_hdr\|udp_hdr\|eth_hdr\|arp_hdr\|icmp_hdr\|icmp6_hdr\|inner_ip_hdr\|vlan_eth_hdr\|skb_network_header\|skb_transport_header\|skb_mac_header\)(skb)
|
 h = (T)(skb->data)
|
 h = (T)(skb->data + a)
|
 h = skb->data
|
 h = skb->data + a
|
 h = (T)\(skb_network_header\|skb_transport_header\|skb_mac_header\)(skb)
)
... when != h = ...
\(pskb_may_pull@q\|__pskb_pull_tail@q\|skb_linearize@q\|skb_cow@q\|skb_cow_head@q\|skb_cow_data@q\|pskb_expand_head@q\|skb_ensure_writable@q\|skb_unclone@q\|pskb_inet_may_pull@q\|skb_vlan_push@q\|skb_vlan_pop@q\)(skb, ...)
... when != h = ...
\(h@p->f\|h@p + a\|fn(..., h@p, ...)\)
@d exists@
type T, U; identifier h, f, fn; expression skb, a, e; position p, q;
@@
(
 T h = \(ip_hdr\|ipv6_hdr\|tcp_hdr\|udp_hdr\|eth_hdr\|arp_hdr\|icmp_hdr\|icmp6_hdr\|inner_ip_hdr\|vlan_eth_hdr\|skb_network_header\|skb_transport_header\|skb_mac_header\)(skb);
|
 T h = (U)(skb->data);
|
 T h = (U)(skb->data + a);
|
 T h = (U)\(skb_network_header\|skb_transport_header\|skb_mac_header\)(skb);
)
... when != h = e
\(pskb_may_pull@q\|__pskb_pull_tail@q\|skb_linearize@q\|skb_cow@q\|skb_cow_head@q\|skb_cow_data@q\|pskb_expand_head@q\|skb_ensure_writable@q\|skb_unclone@q\|pskb_inet_may_pull@q\|skb_vlan_push@q\|skb_vlan_pop@q\)(skb, ...)
... when != h = e
\(h@p->f\|h@p + a\|fn(..., h@p, ...)\)
@script:python depends on report@
p << r.p; q << r.q; h << r.h;
@@
if int(p[0].line) > int(q[0].line):
    coccilib.report.print_report(p[0], "stale-header: %s was read from the packet before line %s, which may move it: read it again" % (h, q[0].line))
@script:python depends on report@
p << d.p; q << d.q; h << d.h;
@@
if int(p[0].line) > int(q[0].line):
    coccilib.report.print_report(p[0], "stale-header: %s was read from the packet before line %s, which may move it: read it again" % (h, q[0].line))
