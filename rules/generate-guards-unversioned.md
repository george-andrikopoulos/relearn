+++
tag = "R:generate-guards-unversioned"
title = "A generator never overwrites content it did not generate"
error_class = "A code or artifact generator overwriting a target file it did not create, destroying hand-authored content that was never generated output"
home = { kind = "project", path = "relearn" }
created = "2026-08-13"
origin = "mined"
status = { kind = "partial", by = "test:refuses_to_clobber_a_file_lacking_the_marker + type:house_types::Plan + lint:clippy::disallowed_methods[std::fs::write]", uncovered = "whether a generator that is a script, or in another language, checks the marker before it writes", date = "2026-12-23" }
incident = "relearn (2026-08-13): emitters write into a target directory that can also hold hand-authored files. Without a guard, a rebuild would clobber a human's file that happens to sit at a generated path. The write side marks every emitted file with a generated-by header and refuses, in a pre-flight pass, to overwrite any existing target lacking that marker -- aborting the whole run rather than leaving a half-generated tree. `relearn verify` is the read-only complement that detects drift after the fact."
+++

A generator that writes into a directory shared with hand-authored files must never overwrite a file it
did not itself generate.

* **Stamp every generated file with a marker** the generator can recognise on its next run.
* **Refuse to overwrite any target that lacks the marker.**
* **Check every target before writing any.** If one is unmarked, abort the whole write before touching
  disk, rather than leave a half-generated tree.

A dropped rule is a lost correction. A clobbered human file is a lost correction the tool itself
destroyed.

Failure-mode check: **if a person had written a file at this path by hand, what would this run do to
it?**
