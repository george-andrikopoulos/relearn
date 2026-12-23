package cases

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"

	"example.com/controls/held"
)

func broken(t *testing.T) string {
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusInternalServerError)
		_, _ = w.Write([]byte(`{}`))
	}))
	t.Cleanup(s.Close)
	return s.URL
}

func TestHitStatus(t *testing.T) { // hit: test a 500 came back as data
	if _, err := HitStatus(t.Context(), http.DefaultClient, broken(t)); err == nil {
		t.Fatal("a 500 came back as data")
	}
}

func TestCleanStatus(t *testing.T) {
	_, err := Get(t.Context(), broken(t))
	if e, ok := errors.AsType[*held.StatusError](err); !ok || e.Code != 500 {
		t.Fatal(err)
	}
}
