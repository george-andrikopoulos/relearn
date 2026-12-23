+++
tag = "R:curl-calls-an-error-page-a-success"
title = "`curl` exits 0 on a 404: use `--fail`, and never run or install what arrived half-way"
error_class = "Downloading with `curl -s url` and testing its exit status, so the HTML of an error page is saved, parsed or run as if it were the file, or piping a download into a shell that runs the part that came before the line dropped"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits nvm 11370fe, cac4c8d; bash-it 7a83c56; dehydrated 2d6cb75 -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:curl-without-fail + lint:sg:download-piped-to-shell", uncovered = "a sign-in page sent with status 200, and options held in a variable", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed it. Reproduced with curl 8.5.0 against a local server: a 404 gave status 0 and an HTML file, and a reply cut off after its first line was run by sh, with status 0 for the pipeline."
+++

| Command | On a 404 | When the line drops |
|---|---|---|
| `curl -s url -o f` | status 0, `f` is the error page | status 18, `f` is a part |
| `curl -sf url -o f` | status 22, no file | status 18, `f` is a part |
| `curl -sf url \| sh` | `sh` runs nothing, status 0 | **runs the part**, status 0 |

```bash
curl -fsSL --retry 3 --max-time 60 -o "$work/x" "$url" || exit
echo "$sha256  $work/x" | sha256sum -c - || exit
mv -- "$work/x" "$dest"
```

* **`-f` always**, and `-S` beside `-s` so that the reason is still printed. `--fail-with-body` keeps the
  server's text when you need it.
* **Download to a temporary name, check, then rename.** nvm had written straight over the installed files, and
  a dropped line left half a program and the message that all was well.
* **Compare a checksum that came another way** than the file did. A login page sent with status 200 passes `-f`.
* **`wget` fails on a 404 and leaves an empty file** under `-O`.
* **If people will pipe your installer into a shell, put it all in a function** and call that on the last line.
* **Give it a limit**: with no `--max-time` it can wait for hours. For a large file use `--speed-limit 1000
  --speed-time 30`, since `--max-time` also ends a download that is going well.

Failure-mode check: **if the server sends a login page with this name, what does the script do with it?**

The status lost in the pipe is `[R:a-pipeline-reports-its-last-command]`.
