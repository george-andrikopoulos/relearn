+++
tag = "R:a-secret-is-not-an-argument"
title = "Pass a secret by file, standard input or environment, never as an argument"
error_class = "Putting a password or a token on a command line, where any user of the machine can read it in the process list and the shell keeps it in its history"
home = { kind = "domain", name = "disclosure" }
created = "2026-12-23"
origin = "codified"
source = "Commits grafana 5219aa459d; acme.sh dac7a3d2; gitea c7f231400; airflow af5e469f8c; argo-cd c012702ce -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Secret + pack-property:test_a_secret_is_not_sent_stored_or_put_on_a_command_line", uncovered = "whether a revealed secret, or one in a script, goes on a command line", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five projects had fixed it. The example ran on Linux."
+++

The arguments of a running program are public on most machines. Its environment can be read only by the same
user and by root.

```bash
some-tool --password s3cret &
ps -eo args | grep -c '[-]-password s3cret'      # 1

curl --config - https://api.example.com <<EOF    # curl reads its options from standard input
header = "Authorization: Bearer $TOKEN"
EOF
```

* **In a tool you write, take the secret from a file or from standard input**: `--password-file`, with `-`
  for standard input.
* **If the flag must stay, warn when it is used**, and name the other way in the help.
* **In a script, use the tool's file or input option**, or its variable: `PGPASSFILE`, `curl --config -`.
* **A shell's built-in `printf` starts no process**, so `printf %s "$TOKEN" | tool` shows nothing. A
  separate program such as `sed` with the secret in its arguments does.
* **Create the file closed to others**, with `umask 077` before it is written. A file that is already there
  keeps its mode, so remove it first.
* **Escape `"` and `\` in a value for `curl --config`.** The token `a"b` arrived as `a`.
* **Prefer a file to the environment for a long-running service.** Children inherit the environment, and
  crash reports print it.

Failure-mode check: **while this runs, what does `ps -eo args` show to another user?**
