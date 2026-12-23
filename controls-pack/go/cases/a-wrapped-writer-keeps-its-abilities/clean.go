package cases

import (
	"fmt"
	"log/slog"
	"net/http"

	"example.com/controls/held"
)

func Log(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		rec := held.Record(w)
		next.ServeHTTP(rec, r)
		slog.InfoContext(r.Context(), "served", "status", rec.Status())
	})
}

func Flush(w http.ResponseWriter) error {
	if err := http.NewResponseController(w).Flush(); err != nil {
		return fmt.Errorf("flush: %w", err)
	}
	return nil
}
