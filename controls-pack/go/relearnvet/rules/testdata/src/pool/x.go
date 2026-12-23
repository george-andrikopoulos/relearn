package pool

import (
	"bytes"
	"sync"
)

var pool = sync.Pool{New: func() any { return new(bytes.Buffer) }}

type cache struct{ b []byte }

func returned() []byte {
	buf := pool.Get().(*bytes.Buffer)
	defer pool.Put(buf)
	return buf.Bytes() // want `memory of the pool`
}

func sliced() []byte {
	buf := pool.Get().(*bytes.Buffer)
	defer func() { buf.Reset(); pool.Put(buf) }()
	b := buf.Bytes()
	return b[:1] // want `memory of the pool`
}

func stored(c *cache) {
	buf := pool.Get().(*bytes.Buffer)
	defer pool.Put(buf)
	c.b = buf.Bytes() // want `memory of the pool`
}

func after() int {
	buf := pool.Get().(*bytes.Buffer)
	b := buf.Bytes()
	pool.Put(buf)
	return len(b) // want `given back to the pool`
}

func twice() {
	buf := pool.Get().(*bytes.Buffer)
	pool.Put(buf)
	pool.Put(buf) // want `given back to the pool`
}

func copied() ([]byte, string) {
	buf := pool.Get().(*bytes.Buffer)
	buf.Reset()
	defer pool.Put(buf)
	return bytes.Clone(buf.Bytes()), string(buf.Bytes())
}
