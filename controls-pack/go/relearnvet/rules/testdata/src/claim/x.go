package claim

import (
	"encoding/binary"
	"errors"
	"io"
)

func bad(h []byte, r io.ByteReader) ([]byte, []string) {
	n, _ := binary.ReadUvarint(r)
	return make([]byte, binary.BigEndian.Uint32(h)), make([]string, 0, n) // want `nothing compared it` `nothing compared it`
}

func good(h []byte) ([]byte, error) {
	n := binary.BigEndian.Uint32(h)
	if n > 1<<20 {
		return nil, errors.New("too long")
	}
	m := min(binary.BigEndian.Uint32(h), 100)
	_ = make([]byte, m)
	_ = make([]byte, binary.BigEndian.Uint16(h))
	_ = make([]byte, len(h))
	return make([]byte, n), nil
}
