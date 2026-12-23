+++
tag = "R:a-mask-knows-one-spelling"
title = "Mask a secret in each form it can be printed in, the longest first"
error_class = "Replacing the exact text of a secret in the output, so the same secret passes when it is escaped, encoded, split over lines, or longer than another masked value it begins with"
home = { kind = "domain", name = "disclosure" }
created = "2026-12-23"
origin = "codified"
source = "Commits airflow c6a4acf8cd, 8400915021; celery c05238bb; cargo f45e34cf5; toolkit 944e6b7 -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it, for different forms. The example ran on Python 3.14."
+++

A masker compares text. Between the secret and the log there is usually something that rewrites it.

```python
s = 'p@ss/w"rd'
mask(f"login {s}")                       # login ***
mask(json.dumps({"pw": s}))              # {"pw": "p@ss/w\"rd"}
mask(quote(s, safe=""))                  # p%40ss%2Fw%22rd
re.sub("abc|abcdef", "***", "abcdef")    # ***def, when both are secrets
```

* **Keep the secret out of the output first.** The mask is for what you missed.
* **Register each form that the program can print**: as it is, JSON-escaped, URL-encoded, Base64, and each
  line of one with several lines.
* **Sort by length, longest first**, so a secret that begins another leaves no tail.
* **Compare field names without regard to case**, and by the names each service uses. `Authorization`,
  `authorization` and a `sig=` in a URL are three spellings.
* **Mask a value made at run time as soon as it exists**: an exchanged token, a signed URL.
* **Do not register an empty or a very short value.** It would mask parts of every line.
* **Mask the whole message, not each piece.** A secret that arrives in two pieces matches neither.

Failure-mode check: **after JSON, a URL and a line break, is it still the text that I search for?**
