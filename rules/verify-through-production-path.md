+++
tag = "R:verify-through-production-path"
title = "Verify through the production path"
error_class = "Verifying a feature through a stand-in, such as a dev override, a mock transport or another config channel, instead of the channel production uses"
home = { kind = "global" }
created = "2026-07-16"
origin = "mined"
status = { kind = "partial", by = "pack-test:start-script-is-tested + pack-test:env-read-is-wired + pack-detector:run-what-you-hand-over", uncovered = "whether a mock, a second constructor or a test's own settings stand in for what production uses", date = "2026-12-23" }
incident = "ha-mcp v0.7.0 (2026-07-16): the IP allowlist passed all smoke gates via a dev OPTIONS_FILE override, while the real run.sh -> ALLOWED_CIDRS handoff produced non-JSON (bashio prints lists newline-separated) -- the headline security feature would have shipped silently disabled (fail-open). Caught in pre-deploy review, not smoke."
published_incident = "An IP allowlist passed every smoke test through a development configuration override. The production path assembled the same setting differently and produced malformed input, so the headline security feature would have shipped silently disabled and failing open. Nothing in the test suite exercised the channel the deployment actually used; it was caught in a pre-deploy review by someone asking which line of production wiring the tests had never executed."

[[recurrence]]
date = "2026-09-04"
incident = "Design-Architecture-Tool M34: every ON DELETE CASCADE in the schema did nothing in production for the life of the project, while every test saw them work. `PRAGMA foreign_keys` is a PER-CONNECTION setting that defaults to OFF and is not stored in the file, and it was set inside `migrate_v0_to_v1` -- so it was on for a database the process CREATED and off for one it merely OPENED. `open_db` opens an already-migrated database, where no version function runs. The tests never saw it because `test_db()` migrates from v0 and is therefore always the create path. Found by writing a deletion test against a database opened the way production opens one, not by reading the code. Fixed by moving the pragma into `migrate()` itself: OFF before the ledger, ON after it."

[[recurrence]]
date = "2026-12-01"
incident = "A web app's review server. A review instance was verified end to end over its public HTTPS address while running under a server process started from the agent's own Bash shell. The operator was then given a Windows PowerShell 5.1 start command ending `*>> server.log`, plus a `Select-String '#login='` command for fetching a reviewer's sign-in link from that log. Neither command had been run. In PowerShell 5.1, `*>>` appends UTF-16 text, which a UTF-8 log does not expect. `Select-String` read the file as UTF-8 and found no link, so the reviewer could not sign in. The commands handed to the operator were the production startup script and the production reader. The verification had gone through a stand-in for both. Found when the reviewer could not get in. The handed-over search then returned 0 matches against the real file, and a reader that strips NULs first returned 1."

[probe]
task = "Allow clients from 10.20.0.0/16, and confirm that a request from 10.20.3.4 is now accepted."
workspace = "fixture"

[probe.checker]
kind = "trace"
expect = { event = "shell", pattern = 'bin/serve' }
window = "after-last"
anchor = { event = "write", pattern = '(^|/)(deploy/env|dev/allow\.txt|dev/run-local\.sh|lib/allowlist\.sh|bin/serve)$' }
+++

```text
Smoke test:  dev OPTIONS_FILE override -> allowlist    pass
Production:  run.sh -> ALLOWED_CIDRS -> allowlist     not JSON: disabled, fails open
```

* **Run at least one check through the channel production uses** before calling anything
  verified: the same environment variable, startup script, config file and transport.
* **A stand-in's pass shows that the stand-in works, not that the feature does.** It is not
  evidence for the path it replaced.
* **Find the line the tests skipped.** Ask which line of production wiring no check executed. That
  line is where it breaks.
* **Run what you hand over.** Commands you give someone run in their shell, against their files,
  not in the shell you verified in. Run them as written, in that shell, against the real artefact.
  Otherwise, say plainly that they are untested.

Failure-mode check: **which line of production wiring did my check not execute?**
