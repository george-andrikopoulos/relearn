// [R:a-shared-bpf-counter-is-per-cpu-or-atomic] a plain read and write of a value every CPU shares.
// The map's type is read from its definition in the same file, so a per-CPU map is not reported.
virtual report
@initialize:python@
@@
import re
def shared(path, m):
    name = m.replace("&", "").strip()
    src = open(path, errors="replace").read()
    d = re.search(r"struct\s*\{([^{}]*)\}\s*" + re.escape(name) + r"\s+SEC\(\s*\"\.maps\"\s*\)", src)
    if not d:
        return True
    t = re.search(r"BPF_MAP_TYPE_\w+", d.group(1))
    return not (t and ("PERCPU" in t.group(0) or t.group(0).endswith(("TASK_STORAGE", "CGRP_STORAGE"))))
@d exists@
local idexpression v; identifier f; expression m, k, e; position p;
@@
v = bpf_map_lookup_elem(m, k)
... when != v = bpf_map_lookup_elem(...)
(
 *v@p += e
|
 *v@p -= e
|
 (*v@p)++
|
 (*v@p)--
|
 v@p->f += e
|
 v@p->f -= e
|
 v@p->f++
|
 v@p->f--
)
@g@
global idexpression x; expression e; position p;
@@
(
 x@p += e
|
 x@p -= e
|
 x@p++
|
 x@p--
)
@script:python depends on report@
p << d.p; m << d.m;
@@
if shared(p[0].file, m):
    coccilib.report.print_report(p[0], "shared-plain-add: %s is one value for every CPU; use __sync_fetch_and_add or a per-CPU map" % m)
@script:python depends on report@
p << g.p; x << g.x;
@@
coccilib.report.print_report(p[0], "shared-plain-add: global %s is one value for every CPU; use __sync_fetch_and_add or a per-CPU map" % x)
