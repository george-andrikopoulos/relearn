// [R:a-bpf-program-lives-as-long-as-its-last-reference] an attachment that no bpf_link owns outlives its service.
virtual report
@r@
position p;
@@
\(bpf_xdp_attach@p\|bpf_set_link_xdp_fd@p\|bpf_set_link_xdp_fd_opts@p\|bpf_tc_attach@p\|bpf_prog_attach@p\|bpf_prog_attach_opts@p\)(...)
@script:python depends on report@
p << r.p;
@@
coccilib.report.print_report(p[0], "attach-without-link: use bpf_program__attach_xdp, _tcx or _cgroup; a link ends with its last reference")
