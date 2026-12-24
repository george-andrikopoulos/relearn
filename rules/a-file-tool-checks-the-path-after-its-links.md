+++
tag = "R:a-file-tool-checks-the-path-after-its-links"
title = "Resolve a path and its links before asking whether it is inside the workspace"
error_class = "Judging whether a path is inside the workspace from its text, by a prefix or with `..` removed, so a link, a sibling folder with a longer name or an archive entry leads outside"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits openai-agents-python e3a03edf; ai cc3e121f5; crewAI 713fa7d01, fac3e3579; OpenHands 51149780a; mcp-atlassian 52b9b09; gemini-cli 567afbbe8 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[std::fs::read_to_string] + pack-property:test_a_path_that_leads_outside_is_refused + pack-test:mcp_stdio:a_path_stays_inside", uncovered = "whether outside Rust a link made between the check and the open is stopped", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Six projects had fixed it. The example ran on Python 3.14 on Windows, with a junction as the link."
+++

A path is text until the file system follows it. A check on the text approves one file, and the open that
follows reaches another.

```python
os.path.normpath(os.path.join(root, p)).startswith(str(root))   # wrong
(root / p).resolve().is_relative_to(root)                       # root is resolved too

# p = "../work-old/k"   wrong: True    right: False     a sibling whose name begins with the root's
# p = "link/k"          wrong: True    right: False     a link that points outside
```

* **Resolve the root and the path, then compare them part by part.** A prefix of characters is not a parent
  folder.
* **For a file that does not exist yet, resolve its parent folder.** Otherwise a write through a linked
  folder goes out. Refuse a last part that is itself a link: a link to a file that did not exist yet passed
  the parent's check, and the write made the file outside.
* **Open so that a link swapped in later fails**: `openat2` with `RESOLVE_BENEATH`, or a library that opens
  each part relative to its folder. `O_NOFOLLOW` guards the last part only, and it opened `link/k`. Between
  the check and the open the tree can change, and the agent's own commands can change it.
* **Know that a hard link passes all of this.** It is a second name for the file, not a link to follow.
* **Check each entry of an archive as it is written.** One entry makes a link and the next writes through
  it. In Python, use `tarfile`'s `data` filter.
* **Put the check where the file is opened**, so that a new tool cannot forget it.

Failure-mode check: **if this path were a link to a private key, what would the tool return?**

The test on the text alone is `[R:a-path-prefix-ends-at-a-separator]`. The same for a URL's path is
`[R:a-path-has-one-form-before-it-is-judged]`.
