package cases

import (
	"fmt"
	"io"
	"net"

	"example.com/controls/heldtest"
)

func HitOpen(addr string) (net.Conn, error) {
	c, err := net.DialTimeout("tcp", addr, limit)
	if err != nil {
		return nil, fmt.Errorf("dial: %w", err)
	}
	if err := handshake(c); err != nil {
		return nil, err // hit: leakonerror
	}
	return c, nil
}

func hitBuild(f *heldtest.Faults) (io.Closer, error) {
	c, err := f.Open()
	if err != nil {
		return nil, err
	}
	if err := f.Step(); err != nil {
		return nil, err
	}
	return c, nil
}
