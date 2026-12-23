+++
tag = "R:a-trim-takes-a-set-of-characters"
title = "Cut a prefix or a suffix with CutPrefix or CutSuffix: Trim, TrimLeft and TrimRight take a set of characters"
error_class = "Passing a prefix or a suffix to strings.Trim, TrimLeft or TrimRight, which removes every leading or trailing character found in that text, so that part of the real value goes too"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits rclone 5d85e6bc9; ingress-nginx cfc7cbc; syncthing e6866ee9; k3s 80bc4519; tailscale ec1e67b1a; telegraf 755b2ec -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearnvet/trimset + lint:staticcheck/SA1024", uncovered = "a constant affix of digits and signs only, and one letter alone", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five Go projects had fixed it, and a sixth had left a digit out of its set. In k3s the trim of a timestamp also removed the digits at the end of the node name, so snapshots did not match their node."
+++

The second argument looks like a word and is read as a set of letters.

```go
strings.TrimLeft("www.wiki.org", "www.")        // "iki.org"
strings.TrimPrefix("www.wiki.org", "www.")      // "wiki.org"
strings.TrimRight("mason.json", ".json")        // "ma"
strings.TrimRight("node-10-1700000123", "-0123456789")   // "node": the 10 went as well

host, ok := strings.CutPrefix("www.wiki.org", "www.")    // "wiki.org", true
```

The results are from Go 1.27. A test with `www.example.org` passes with both forms.

* **Remove a fixed text with `CutPrefix` or `CutSuffix`** (1.20). They also say whether it was there.
* **Remove a variable tail by its separator**: `strings.LastIndexByte(s, '-')`, then slice.
* **Keep `Trim`, `TrimLeft` and `TrimRight` for real sets**, such as `"/"` or `" \t"`, where any number of
  them in any order may go.
* **Read a set letter by letter.** Tailscale's set of digits had no 6, and `365d` did not parse. Use
  `strings.TrimRightFunc` with a function that names the class.
* **Run `staticcheck`.** SA1024 reports a set that holds one character twice, such as `"www."` or `"uuid:"`. No
  character repeats in `".json"`, and it says nothing there. `go vet` reports neither.
* **Test with a value that begins or ends with a letter of the affix.**

Failure-mode check: **would the result be right if the rest of the text began with one of these letters?**

In Rust, `trim_start_matches` takes the whole text but removes it again and again. `strip_prefix` removes it
once.
