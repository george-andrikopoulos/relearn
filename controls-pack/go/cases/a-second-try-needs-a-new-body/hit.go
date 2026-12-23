package cases

import (
	"context"
	"io"
	"net/http"
	"strings"
	"time"
)

var client = &http.Client{Timeout: 10 * time.Second}

func HitSameRequest(req *http.Request) {
	for range 2 {
		resp, err := client.Do(req) // hit: retrybody forbidigo
		if err == nil {
			resp.Body.Close()
		}
	}
}

func HitSameBody(ctx context.Context, url, text string) {
	body := io.Reader(strings.NewReader(text))
	for range 2 {
		req, err := http.NewRequestWithContext(ctx, http.MethodPost, url, body) // hit: retrybody
		if err != nil {
			return
		}
		resp, err := client.Do(req)
		if err == nil {
			resp.Body.Close()
		}
	}
}
