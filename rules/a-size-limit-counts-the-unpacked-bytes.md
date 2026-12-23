+++
tag = "R:a-size-limit-counts-the-unpacked-bytes"
title = "Limit the bytes that come out of the decompressor, not only those that go in"
error_class = "Limiting a compressed body by the size that arrived, so a small request or response unpacks to gigabytes in memory"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits undici 7aac7f12; grpc-go 761e655b; tonic c1e6206; vector 3162ed1a2; urllib3 24d7b67; gitea 4f1f6d777; okhttp 84a028d8 -- read 2026-12-23"
status = { kind = "partial", by = "lint:unpacked-without-limit-go + lint:unpacked-without-limit-js + pack-test:blackbox:a-size-limit-counts-the-unpacked-bytes", uncovered = "archives, images, WebSocket and gRPC messages, and answers that a client unpacks", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Seven projects had fixed it, in clients as well as servers. The examples ran on Python 3.14 and Go."
+++

Two hundred million zero bytes are 194,421 bytes of gzip. A limit on the request sees the second number.

```go
body := http.MaxBytesReader(w, r.Body, 1<<20)            // 98,040 bytes arrived: passes
z, _ := gzip.NewReader(body)
io.Copy(dst, z)                                          // 50,000,000 bytes, no error

n, err := io.Copy(dst, io.LimitReader(z, 1<<20+1))       // stops at 1,048,577
if n > 1<<20 { /* refuse */ }
```

* **Put a second limit after the decompressor**, and count while reading. A check on the finished buffer
  comes too late.
* **Read one byte more than the limit**, so that "too large" and "exactly full" are different.
* **Limit the number of encodings.** `Content-Encoding: gzip, gzip, gzip` multiplies each time. urllib3
  stops at five.
* **Do the same in a client.** Go's unpacks a gzip response by itself, and then the length it reports is
  unknown.
* **Look for the hidden ones**: a gRPC message, a WebSocket frame, a compressed token, a zip entry, a PNG.
* **For an archive, limit the total and the number of entries.** The sizes in its directory are claims.

Failure-mode check: **how many bytes can one request of the allowed size become?**

The other limits are `[R:every-request-has-a-limit]`.
