package cases

import (
	"bytes"
	"fmt"
	"sync"
)

var pool = sync.Pool{New: func() any { return new(bytes.Buffer) }} // hit: forbidigo

func HitRender(n int) []byte {
	buf, ok := pool.Get().(*bytes.Buffer)
	if !ok {
		buf = new(bytes.Buffer)
	}
	buf.Reset()
	defer pool.Put(buf)
	fmt.Fprintf(buf, "customer %d", n)
	return buf.Bytes() // hit: poolescape
}

func HitTwice(buf *bytes.Buffer) {
	pool.Put(buf)
	pool.Put(buf) // hit: poolescape
}
