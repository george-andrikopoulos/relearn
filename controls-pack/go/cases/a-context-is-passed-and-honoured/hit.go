// Package cases holds the mistake in hit.go and the correct form in clean.go. A comment `hit: x` names the
// check that must report its line.
package cases

import (
	"context"
	"net/http"
	"time"
)

type Hit struct {
	ctx context.Context // hit: containedctx
}

func HitRoot() error { return query(context.Background()) } // hit: forbidigo

func HitBroken(ctx context.Context) error { return query(context.TODO()) } // hit: contextcheck forbidigo

func HitLost(ctx context.Context) context.Context {
	ctx, _ = context.WithTimeout(ctx, time.Second) // hit: govet/lostcancel
	return ctx
}

func HitRequest(url string) (*http.Request, error) {
	return http.NewRequest(http.MethodGet, url, nil) // hit: noctx
}

func HitWait(ctx context.Context, in chan int) int {
	time.Sleep(time.Second) // hit: ctxblock
	return <-in             // hit: ctxblock
}

func HitCleanup(ctx context.Context, release func(context.Context) error) error {
	return release(context.WithoutCancel(ctx)) // hit: ctxdetached
}

func query(ctx context.Context) error { return ctx.Err() }
