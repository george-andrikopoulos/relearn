package cases

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"

	"example.com/controls/held"
)

const maxBody = 1 << 20

func Frame(b []byte) ([]byte, error) {
	r := bytes.NewReader(b)
	var h [4]byte
	if _, err := io.ReadFull(r, h[:]); err != nil {
		return nil, fmt.Errorf("read header: %w", err)
	}
	return held.ReadAnnounced(r, uint64(binary.BigEndian.Uint32(h[:])), maxBody)
}

func All(r io.Reader) ([]byte, error) { return held.ReadAtMost(r, maxBody) }
