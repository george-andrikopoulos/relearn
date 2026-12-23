package cases

import (
	"encoding/binary"
	"io"
)

func HitFrame(b []byte) []byte {
	if len(b) < 4 {
		return nil
	}
	return make([]byte, binary.BigEndian.Uint32(b)) // hit: claimedlen
}

func HitCut(b []byte) []byte {
	if len(b) < 2 {
		return nil
	}
	n := int(b[0])<<8 | int(b[1])
	return b[2 : 2+n]
}

func HitAll(r io.Reader) ([]byte, error) { return io.ReadAll(r) } // hit: forbidigo
