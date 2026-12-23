package cases

import (
	"context"
	"fmt"
	"io"
	"net"
	"time"

	"example.com/controls/held"
	"example.com/controls/heldtest"
)

const limit = time.Second

func handshake(c net.Conn) error {
	if err := c.SetDeadline(time.Time{}); err != nil {
		return fmt.Errorf("set the deadline: %w", err)
	}
	return nil
}

func Open(ctx context.Context, addr string) (net.Conn, error) {
	return held.Build(func(u *held.Undo) (net.Conn, error) {
		c, err := (&net.Dialer{Timeout: limit}).DialContext(ctx, "tcp", addr)
		if err != nil {
			return nil, fmt.Errorf("dial: %w", err)
		}
		u.Add(c.Close)
		if err := handshake(c); err != nil {
			return nil, fmt.Errorf("handshake: %w", err)
		}
		return c, nil
	})
}

func build(f *heldtest.Faults) (io.Closer, error) {
	return held.Build(func(u *held.Undo) (io.Closer, error) {
		c, err := f.Open()
		if err != nil {
			return nil, fmt.Errorf("open: %w", err)
		}
		u.Add(c.Close)
		if err := f.Step(); err != nil {
			return nil, fmt.Errorf("step: %w", err)
		}
		return c, nil
	})
}
