package cases

import (
	"context"
	"encoding/json"
	"net/http"
)

func HitGet(url string) (int, error) {
	resp, err := http.Get(url) // hit: noctx bodyclose forbidigo
	if err != nil {
		return 0, err
	}
	return resp.StatusCode, nil
}

func HitStatus(ctx context.Context, c *http.Client, url string) (v map[string]int, err error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	resp, err := c.Do(req) // hit: statusread forbidigo
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()
	return v, json.NewDecoder(resp.Body).Decode(&v)
}

func HitClient() *http.Client {
	return &http.Client{CheckRedirect: nil} // hit: httplimits
}

func HitServe(h http.Handler) error { return http.ListenAndServe(":1", h) } // hit: gosec/G114 forbidigo

func HitServer(h http.Handler) *http.Server { return &http.Server{Addr: ":1", Handler: h} } // hit: gosec/G112 httplimits

func HitNew() *http.Server { return new(http.Server) } // hit: httplimits
