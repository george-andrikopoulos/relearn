package cases

import "context"

func Select(ctx context.Context, in <-chan int, use func(int)) {
	for {
		select {
		case <-ctx.Done():
			return
		case v := <-in:
			use(v)
		}
	}
}

func Switch(xs []int, use func(int)) {
loop:
	for _, x := range xs {
		switch x {
		case 0:
			break loop
		default:
			use(x)
		}
	}
	use(-1)
}
