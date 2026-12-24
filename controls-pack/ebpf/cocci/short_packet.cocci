// [R:a-packet-header-may-not-be-in-the-linear-part] a program on an skb that reads directly, in a file that never pulls.
virtual report
@pull@ @@
\(bpf_skb_pull_data\|bpf_skb_load_bytes\|bpf_skb_load_bytes_relative\|bpf_dynptr_from_skb\|bpf_dynptr_slice\)(...)
@r depends on !pull@ identifier f, s; position p; type T; @@
T f(struct __sk_buff *s) { <+... s->data_end@p ...+> }
@script:python depends on report@ p << r.p; f << r.f; @@
coccilib.report.print_report(p[0], "short-packet: %s compares with data_end and nothing here pulls the headers, so it treats a packet with its headers in a fragment as short" % f)
