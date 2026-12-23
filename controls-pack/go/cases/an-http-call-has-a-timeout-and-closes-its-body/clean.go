package cases

import (
	"context"
	"net/http"
	"time"

	"example.com/controls/held"
)

func Get(ctx context.Context, url string) ([]byte, error) {
	c, err := held.NewClient(10*time.Second, 1<<20)
	if err != nil {
		return nil, err
	}
	return c.Do(ctx, held.Call{Method: http.MethodGet, URL: url}, 1)
}

func Server(h http.Handler) *http.Server {
	return &http.Server{Addr: ":1", Handler: h, ReadHeaderTimeout: 5 * time.Second, WriteTimeout: 30 * time.Second, IdleTimeout: time.Minute}
}
