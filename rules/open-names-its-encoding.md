+++
tag = "R:open-names-its-encoding"
title = "Every text read and write names its encoding"
error_class = "Calling `open()`, `Path.read_text()`, `write_text()`, `subprocess.run(text=True)` or `TextIOWrapper` without an `encoding`, so the platform's locale decides -- a legacy code page such as cp1252 on most Windows installs, UTF-8 on Linux and macOS -- and a file written on one machine fails to decode on another with UnicodeDecodeError, or decodes without error into mojibake that is then processed and written back"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits black eedfc38; flask 33145c36; pip dc9efc856 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:text-without-encoding + lint:ruff:PLW1514", uncovered = "a text file that a library opens for you", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The omission passes on every machine whose locale is UTF-8, which is every Mac and every Linux runner, so the platform where it fails is exactly the one the test suite does not run on."
+++

Text I/O without an `encoding` argument uses the locale's preferred encoding. On Linux and
macOS that is almost always UTF-8, which is why the omission passes every test on a Mac and
on a Linux CI runner. On Windows it is usually a legacy code page — cp1252 in Western locales
— so the same code reads a UTF-8 file containing `é` or `—` as two or three wrong characters,
or raises `UnicodeDecodeError` on a byte the code page does not map.

The silent case is the expensive one: cp1252 maps almost every byte, so a UTF-8 file often
decodes **without error** into mojibake, which the program processes and writes back,
corrupting the file it was only asked to read.

* **Name it every time**: `open(p, encoding="utf-8")`, `p.read_text(encoding="utf-8")`,
  `subprocess.run(..., text=True, encoding="utf-8")` when the child is known to write UTF-8.
  When the locale is genuinely wanted — output for a user's console — say so with
  `encoding="locale"` (3.10+), which states the decision instead of inheriting it.
* **Bytes stay bytes until a decision is made.** Read in binary when the encoding is unknown
  or the data is not text, and decode at the boundary with an explicit codec and an explicit
  `errors=` policy. `errors="ignore"` deletes data; prefer `"strict"` and handle the failure,
  or `"replace"` where the loss is acceptable and visible.
* **CSV is text with its own line handling**: `open(p, newline="", encoding="utf-8")`. A UTF-8
  file saved by a spreadsheet often starts with a byte-order mark; `encoding="utf-8-sig"`
  reads it with or without one.

PEP 597 (3.10) added `EncodingWarning`, enabled with `-X warn_default_encoding`, which reports
every call that relies on the default, `subprocess` with `text=True` included; turn it on in the test
run. ruff's `PLW1514` flags `open`, `Path.read_text`, `TextIOWrapper` and `NamedTemporaryFile` without
`encoding`. It is a preview rule: without `preview = true` ruff prints a warning, checks nothing and
exits 0. It does not look at `subprocess`.

Python 3.15 made UTF-8 the default (PEP 686). On the same Windows machine, the same line read `é` as two
wrong characters on 3.14 and as `é` on 3.15. An argument whose meaning changes with the interpreter
version is one to write down.

This is `[R:xplat-fixtures]` at the level of an API call: the bug lives exactly where the
platforms differ, and a suite that runs on one platform cannot see it.

Failure-mode check, for every text read or write: **what does this line do on a Windows
machine with a cp1252 locale, given a file containing one non-ASCII character?**
