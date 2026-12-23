package leak

import (
	"errors"
	"io"
	"net"
	"os"
)

type server struct{ c net.Conn }

func handshake(net.Conn) error     { return nil }
func newServer(c net.Conn) *server { return &server{c} }

func bad(addr string) (net.Conn, error) {
	c, err := net.Dial("tcp", addr)
	if err != nil {
		return nil, err
	}
	if err := handshake(c); err != nil {
		return nil, err // want `c, opened on line 16, is still open`
	}
	return c, nil
}

func half(name string) (*os.File, error) {
	f, err := os.Open(name)
	if err != nil {
		return nil, err
	}
	if _, err := io.ReadFull(f, make([]byte, 4)); err != nil {
		f.Close()
		return nil, err
	}
	_, err = f.Stat()
	if err != nil {
		return nil, err // want `f, opened on line 27`
	}
	return f, nil
}

func deferred(addr string) (_ net.Conn, err error) {
	c, err := net.Dial("tcp", addr)
	if err != nil {
		return nil, err
	}
	defer func() {
		if err != nil {
			c.Close()
		}
	}()
	if err := handshake(c); err != nil {
		return nil, err
	}
	return c, nil
}

func handedOn(addr string) (*server, error) {
	c, err := net.Dial("tcp", addr)
	if err != nil {
		return nil, err
	}
	s := newServer(c)
	if s.c == nil {
		return nil, errors.New("no connection")
	}
	return s, nil
}

func second(addr string) (net.Conn, error) {
	c, err := net.Dial("tcp", addr)
	if err == nil {
		return c, nil
	}
	return nil, err
}
