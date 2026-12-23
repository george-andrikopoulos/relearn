package cases

import (
	"context"
	"errors"
	"fmt"
	"regexp"

	"example.com/controls/held"
)

var ErrNegative = errors.New("negative")

var name = regexp.MustCompile(`^[a-z]+$`)

func Parse(n int) (int, error) {
	if n < 0 {
		return 0, fmt.Errorf("%d: %w", n, ErrNegative)
	}
	return n, nil
}

func Named(s string) bool { return name.MatchString(s) }

func Work(ctx context.Context, f func(context.Context) error) error {
	return held.Run(ctx, 4, func(_ context.Context, s *held.Scope) error { return s.Go(f) })
}
