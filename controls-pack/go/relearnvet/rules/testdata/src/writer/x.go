package writer

import "net/http"

type hides struct { // want `hides Flush, Hijack`
	http.ResponseWriter
	code int
}

type inField struct{ w http.ResponseWriter } // want `inField hides Flush`

func (i inField) Header() http.Header         { return i.w.Header() }
func (i inField) Write(b []byte) (int, error) { return i.w.Write(b) }
func (i inField) WriteHeader(c int)           { i.w.WriteHeader(c) }

type keeps struct{ http.ResponseWriter }

func (k keeps) Unwrap() http.ResponseWriter { return k.ResponseWriter }

type holds struct{ w http.ResponseWriter }

func asserts(w http.ResponseWriter, _ *http.Request) {
	if f, ok := w.(http.Flusher); ok { // want `does not satisfy this assertion`
		f.Flush()
	}
	switch w := w.(type) {
	case http.Hijacker: // want `does not satisfy this assertion`
		_ = w
	}
	_ = http.NewResponseController(w).Flush()
}
