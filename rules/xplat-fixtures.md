+++
tag = "R:xplat-fixtures"
title = "A test fixture must work on every OS the repository runs on"
error_class = "Writing a test fixture or verifier that passes only on the authoring OS, such as a hardcoded target path, a shell-script stub, a raw-versus-canonical path assertion or an unstripped CR in another tool's output, so a green run certifies one platform while claiming to certify the repository"
home = { kind = "domain", name = "rust" }
created = "2026-07-20"
origin = "mined"
status = { kind = "partial", by = "hook:no-constructed-target-path", uncovered = "uncanonicalised path comparison, stray CRs in another tool's output, and interpreter stubs", date = "2026-11-02" }
incident = "Ferridis (2026-07-20): three tests green on Linux and broken on Windows -- a hardcoded `target/release/mcp_consumer` path that spawned a stale Linux ELF (os error 193), a bash stub for `claude-cli` on a machine with no bash, and an `AllowedCwd` assertion comparing a raw path against a canonicalized one, which on Windows returns the extended-length `\\\\?\\C:\\...` form. Recurred at the tooling layer 2026-08-16: `verify-wiring.sh` reported the same hook wiring as both 'declared but NOT live' and 'live-only' -- a self-contradicting permanent FAIL -- because Windows jq terminates lines with CRLF and command substitution strips the trailing newline but leaves the final line's CR."
published_incident = "Three tests were green on one operating system and broken on the other: a hardcoded path to a build output that spawned a stale binary of the wrong architecture, a shell stub for a command on a machine with no shell to run it, and a path assertion comparing a raw path against a canonicalised one, which on the second platform returns an extended-length form that never matches. The class returned at the tooling layer, where a verification script reported the same wiring as both declared-but-not-live and live-only — a stray carriage return on exactly one record per stream, invisible on the platform it was written on. A fixture that passes only where it was written does not fail; it certifies."

[[detector]]
name = "no-constructed-target-path"
engine = "line-regex"
pattern = '"[^"]*target(/|\\\\)(debug|release)\b'
comment = "//"
allow = "allow:target-path"
files = ["**/tests/**/*.rs", "**/tests.rs", "**/*_test.rs", "**/*_tests.rs", "**/build.rs"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "A literal target/<profile> path ignores CARGO_TARGET_DIR and the platform's executable suffix, so it passes on the authoring machine and fails as an exec error elsewhere. Use CARGO_BIN_EXE_<name> for this crate's bins, or start at current_exe() and join EXE_SUFFIX."

[[detector.fixture]]
path = "tests/cli.rs"
input = 'let bin = Path::new("target/debug/relearn");'
expect = "hit"

[[detector.fixture]]
path = "tests/cli.rs"
input = 'let bin = PathBuf::from("..\\target\\release\\relearn.exe");'
expect = "hit"

[[detector.fixture]]
path = "tests/cli.rs"
input = 'let bin = env!("CARGO_BIN_EXE_relearn");'
expect = "clean"

[[detector.fixture]]
path = "tests/cli.rs"
input = 'let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));'
expect = "clean"

[[detector.fixture]]
path = "src/paths.rs"
input = 'let bin = Path::new("target/debug/relearn");'
expect = "clean"
+++

A test that passes only on the machine that wrote it is a latent lie, and an expensive one. It
does not fail; it certifies.

```rust
let bin = Path::new("target/debug/relearn"); // no CARGO_TARGET_DIR, no .exe
let bin = env!("CARGO_BIN_EXE_relearn");    // right on every OS
```

* **Where the repository is worked on from more than one OS, write each fixture for every one
  of them.** This covers every fixture that spawns a process, locates a binary, compares
  filesystem paths or parses another tool's output. A fixture that is not written for an OS
  reports success on the authoring OS indefinitely.
* **Locate a sibling binary from the running test, never from a constructed path.** For the
  bins of the crate under test, use `CARGO_BIN_EXE_*`, which exists only for those. For
  anything else, start at `current_exe()`, pop `deps`, pop the profile directory, and join the
  name with `std::env::consts::EXE_SUFFIX`.
* **Replace a literal `target/<profile>/<name>` with one of those two.** The literal ignores
  both `CARGO_TARGET_DIR` and the platform's executable suffix. Its failure is an exec error,
  not a missing-file error, so it reads as a broken binary rather than a broken path.
* **Write a fixture that must run as a child process as a small program in the repository's
  language.** Compile it once per test run into `CARGO_TARGET_TMPDIR`, behind a `OnceLock`.
  The toolchain is guaranteed present wherever the tests run; an interpreter is not.
* **When generating that program's source, write the payload with a byte-level write.** A
  formatting macro parses braces in the payload as format placeholders.
* **Canonicalize both sides before any path comparison.** On Windows, `canonicalize` returns
  the extended-length form. A prefix or equality assertion against a raw path then fails for a
  path that is in fact correct.
* **Strip carriage returns from another tool's output before comparing it.** Many ports end
  lines with CRLF. Capturing a command's output removes the trailing newline but leaves the
  final line's CR. Exactly one record per stream then carries a stray byte and never matches
  its twin. The result looks like real drift and is invisible on the other OS. The check stays
  red, and an always-red check is a muted check.
* **Count a green run as evidence for the OS it ran on, and no other.** A fixture recorded as
  an enforcing artefact on the strength of a single-platform run is a claim about a guarantee.
  That guarantee was never tested where it was most likely to break.

Failure-mode check: **has this fixture run green on every OS the repository runs on?**

This rule is the in-flight half of a pair:

* This rule governs bytes in flight: what a tool emits into a pipe at runtime. No file
  attribute can reach them, so the fix belongs at the consuming end.
* Its sibling governs bytes at rest: what a checkout puts on disk, fixed once and structurally
  in `.gitattributes`.
* A repository can satisfy either and fail the other.
