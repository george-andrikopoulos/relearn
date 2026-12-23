package cases

import (
	"context"
	"net/http"
	"time"

	"example.com/controls/held"
)

func Send(ctx context.Context, url, text string) ([]byte, error) {
	c, err := held.NewClient(10*time.Second, 1<<20)
	if err != nil {
		return nil, err
	}
	return c.Do(ctx, held.Call{Method: http.MethodPost, URL: url, Body: []byte(text)}, 3)
}
