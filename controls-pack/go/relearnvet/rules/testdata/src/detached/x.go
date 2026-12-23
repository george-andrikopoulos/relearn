package detached

import (
	"context"
	"time"
)

func unlock(context.Context) {}

func bad(ctx context.Context) {
	defer unlock(context.WithoutCancel(ctx)) // want `drops the deadline`
	c := context.WithoutCancel(ctx)          // want `drops the deadline`
	unlock(c)
}

func good(ctx context.Context) {
	c, cancel := context.WithTimeout(context.WithoutCancel(ctx), time.Second)
	defer cancel()
	unlock(c)
	d := context.WithoutCancel(ctx)
	d, stop := context.WithTimeout(d, time.Second)
	defer stop()
	unlock(d)
}
