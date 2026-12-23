+++
tag = "R:filepath-is-for-this-machine-only"
title = "Use filepath for files on this machine, and path for every name that another system reads"
error_class = "Building a URL, an object key, an archive entry or a path inside a Linux container with path/filepath, or a local file name with path, so that a program that works on Linux writes the wrong separator on Windows"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits minikube 001c4fc7b; seaweedfs 01fc31cb; hugo 4eb1650b; cli 927e4c7; act 014d71a -- read 2026-12-23"
status = { kind = "partial", by = "type:held.GuestPath + lint:relearnvet/remotepath", uncovered = "a path for a container, a bucket or a command line that is kept in a string", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five Go projects had fixed it, in both directions. On Linux the two packages give the same text, so no test there can fail."
+++

| Go 1.27 on Windows | `filepath` | `path` |
|---|---|---|
| `Join("var", "lib", "etcd")` | `var\lib\etcd` | `var/lib/etcd` |
| `Base` of `C:\u\a.yml` | `a.yml` | `C:\u\a.yml` |
| `Match("a*", "a/b")` | **true** | false |
| `IsAbs("/etc")` | false | true |

On Linux, `filepath` gave the `path` column in all four rows.

* **Ask who opens the name.** This process, on this machine: `filepath`. A container, a cluster, a bucket, a
  URL, an archive, an `fs.FS` or `embed.FS`: `path`.
* **Give remote paths a type of their own**, such as `type GuestPath string` with its own `Join`. Then the
  compiler keeps the two apart, and a wrong import does not.
* **Convert once, where a name crosses over**: `filepath.ToSlash` on the way out, `filepath.FromSlash` or
  `filepath.Localize` on the way in. Localize also refuses a name that this system cannot hold.
* **`ToSlash` on Linux changes nothing.** A Windows path that arrives on a Linux server keeps its backslashes.
* **Build a URL with `net/url`.** `path.Join("https://h.example", "v1")` gives `https:/h.example/v1`. Use
  `url.JoinPath`.
* **Run the tests on Windows too.** For a folder that holds only remote paths, let `depguard` forbid
  `path/filepath`. minikube left a warning in the import list.

Failure-mode check, for each `Join`: **which system will open this name, and which separator does it use?**

A path from outside is cleaned first: `[R:a-path-has-one-form-before-it-is-judged]`.
