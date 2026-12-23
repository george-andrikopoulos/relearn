package cases

import (
	"bytes"
	"fmt"

	"example.com/controls/held"
)

var buffers held.Buffers

func Render(n int) ([]byte, error) {
	return buffers.Bytes(func(b *bytes.Buffer) error {
		if _, err := fmt.Fprintf(b, "customer %d", n); err != nil {
			return fmt.Errorf("render: %w", err)
		}
		return nil
	})
}
