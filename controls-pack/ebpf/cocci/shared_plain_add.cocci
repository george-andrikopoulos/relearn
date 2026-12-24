// [R:a-shared-bpf-counter-is-per-cpu-or-atomic] a plain read and write of a value every CPU shares.
// The map's type is read from its definition in the same file, so a per-CPU map is not reported.
virtual report
@initialize:python@
@@
import re
def shared(path, m):
    name = m.replace("&", "").strip()
    src = open(path, errors="replace").read()
    n = re.escape(name)
    if re.search(r"\bBPF_PERCPU_\w+\(\s*" + n + r"\b", src):   # BCC
        return False
    d = re.search(r"struct\s*\{([^{}]*)\}\s*" + n + r"\s+(?:SEC\(\s*\"\.maps\"\s*\)|__section_maps\w*)", src) or \
        re.search(r"\b" + n + r"\b[^;={}]*=\s*\{([^{}]*)\}", src)   # libbpf, then the older forms
    if not d:       # defined in another file: its type is not known here
        return False
    t = re.search(r"BPF_MAP_TYPE_\w+", d.group(1))
    return not (t and ("PERCPU" in t.group(0) or t.group(0).endswith(("TASK_STORAGE", "CGRP_STORAGE"))))
@d exists@
local idexpression v; identifier f, look =~ "map_lookup_elem$"; expression m, k, e; position p;
@@
v = look(m, k)
... when != v = look(...)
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
