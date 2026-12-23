package cases

import (
	"context"

	"example.com/controls/held"
)

func Numbers(ctx context.Context, n int, use func(int)) error {
	return held.Run(ctx, 2, func(_ context.Context, s *held.Scope) error {
		in, err := held.Produce(s, 0, func(_ context.Context, emit func(int) error) error {
			for i := range n {
				if err := emit(i); err != nil {
					return err
				}
			}
			return nil
		})
		if err != nil {
			return err
		}
		for v := range in {
			use(v)
		}
		return nil
	})
}
