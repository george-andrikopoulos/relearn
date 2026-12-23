+++
tag = "R:an-error-answer-ends-the-handler"
title = "Return right after you write an error answer"
error_class = "Writing an error status with http.Error or a helper like it and forgetting the return, so that the handler goes on, does the refused work and adds a second answer to the first"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits VictoriaMetrics fe022ed79; vault 512398206, 6c9d585fe; prometheus c20c88e0d, 68d0d3eee; caddy c35ba558; syncthing 4dfb9d7c; gitea b6f15c794; mattermost d2a9819b2, 9d06c9de9; go e64f7ef03f -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Handler + lint:relearnvet/answerreturn + pack-test:heldtest.Refuses", uncovered = "an answer method that gets neither the writer nor an error", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Eight projects had fixed it. Vault recorded its case as a security fix, and mattermost fixed six handlers in one commit after two in another."
+++

`http.Error` writes the answer. It does not leave the handler.

```go
func remove(w http.ResponseWriter, r *http.Request) {
    id := r.URL.Query().Get("id")
    if id == "" {
        http.Error(w, "id is required", http.StatusBadRequest)   // no return
    }
    deleteUser(id)
    json.NewEncoder(w).Encode(map[string]string{"status": "deleted"})
}
```

On Go 1.27.5 the client got status 400, and the body held both `id is required` and
`{"status":"deleted"}`. The delete had run. The compiler and `go vet` said nothing.

* **Let handlers return an error, and write it in one place.** Nobody can then write an error and go on:

```go
type Handler func(w http.ResponseWriter, r *http.Request) error

func (h Handler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
    if err := h(w, r); err != nil { writeError(w, err) }   // the only http.Error in the program
}
```

* **After the first byte of the body it is too late for a status.** The error text went out behind half a
  JSON document, with status 200. Build the body first, or end the connection with
  `panic(http.ErrAbortHandler)`.
* **Turn on `errcheck`**, which golangci-lint does by default. If such a handler calls `badRequest("id")`
  and forgets the `return`, the lost error is reported.
* **Forbid `http.Error` elsewhere** with `forbidigo`, once the program has that one place.
* **The same holds for a helper that sets a field**, such as mattermost's `c.Err`. Setting it stops nothing.
* **Test the refusal by its effect**: assert that the work did not happen, not only that the status is 400.

Failure-mode check, for each line that writes an error: **what is the next line that runs?**

An error that is lost, not answered twice, is `[R:every-error-is-checked-and-wrapped]`.
