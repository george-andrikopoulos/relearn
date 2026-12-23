package cases

import "context"

func HitSelect(ctx context.Context, in <-chan int, use func(int)) {
	for {
		select {
		case <-ctx.Done():
			break // hit: staticcheck/SA4011
		case v := <-in:
			use(v)
		}
	}
}

func HitSwitch(xs []int, use func(int)) {
	for _, x := range xs {
		switch x {
		case 0:
			break // hit: staticcheck/SA4011
		default:
			use(x)
		}
	}
}
