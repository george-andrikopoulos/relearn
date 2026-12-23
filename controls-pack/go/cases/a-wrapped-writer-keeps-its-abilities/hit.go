package cases

import "net/http"

type hitRecorder struct { // hit: writerunwrap
	http.ResponseWriter
	code int
}

func HitLog(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		next.ServeHTTP(&hitRecorder{ResponseWriter: w}, r)
	})
}

func HitFlush(w http.ResponseWriter) {
	if f, ok := w.(http.Flusher); ok { // hit: writerunwrap
		f.Flush()
	}
}
