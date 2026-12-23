+++
tag = "R:a-rust-file-holds-more-than-rust"
title = "Before editing SQL, an HTTP handler or unsafe code in a Rust file, open the rule set for it"
error_class = "Writing the SQL in a string, the HTTP handler or the `unsafe` block of a Rust file with only the Rust rules in mind, because the rule set for that subject is chosen by file name or by request, and a `.rs` file brings in neither"
home = { kind = "domain", name = "rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-detector:gates/subjects-are-named.sh + pack-detector:ast-grep[sql-in-rust]", uncovered = "whether the rule set named in CLAUDE.md was opened, and a subject that no pattern knows", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21. Counted on 2026-12-21 across the author's own repositories: about 400 SQL statements in 77 Rust files, and 27 `.sql` files, which are the only ones that load the SQL rules by themselves."
+++

Rule sets load by file name, and a `.rs` file loads the ones for Rust. What is inside the file can belong
to another subject, and nothing announces that its rules were not loaded.

| The Rust file has | Open |
|---|---|
| SQL in a string, `sqlx::query!`, `rusqlite` | `domain-sql` |
| a route, a handler, an extractor, a middleware | `domain-http-api` |
| `unsafe`, `extern`, a raw pointer, `windows-sys` or `libc` | `domain-unsafe-rust` |
| tokens, sessions, passkeys, permissions | `domain-iam` |
| a hot path with a latency bound | `domain-low-latency` |
| HTML or CSS, in a template or a string | `domain-html` |
| `aya`, `aya_ebpf`, a BPF map, a probe or a loader | `domain-ebpf` |
| `kernel::`, `module!`, a Rust-for-Linux module | `domain-kernel-module` |

* **Open it before the first edit**, not after the review. If a set is not installed, say so and go on.
* **Only the ones that the change touches.** Loading all of them costs attention that the task needs.
* **In a new project, name the chosen sets in its `CLAUDE.md`**, so that each session opens them without
  having to notice.
* **Better: move the subject into its own file.** `include_str!("orders.sql")` and
  `sqlx::query_file!` put SQL where its rules load by themselves, and where its own tools can check it.

Failure-mode check, for each Rust file about to change: **which language or protocol other than Rust is
written in it?**
