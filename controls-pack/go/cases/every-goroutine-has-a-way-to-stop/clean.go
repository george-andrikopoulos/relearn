package cases

import (
	"context"
	"time"

	"example.com/controls/held"
)

func Poll(ctx context.Context, every time.Duration, work func()) {
	t := time.NewTicker(every)
	defer t.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-t.C:
			work()
		}
	}
}

func Each(ctx context.Context, urls []string, fetch func(context.Context, string) error) error {
	return held.Run(ctx, 8, func(_ context.Context, s *held.Scope) error {
		for _, u := range urls {
			if err := s.Go(func(ctx context.Context) error { return fetch(ctx, u) }); err != nil {
				return err
			}
		}
		return nil
	})
}
