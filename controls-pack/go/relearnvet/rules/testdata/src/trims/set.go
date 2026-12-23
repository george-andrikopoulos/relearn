package trims

import (
	"bytes"
	"strings"
)

// After rclone 5d85e6bc9, k3s 80bc4519, tailscale ec1e67b1a and telegraf 755b2ec.
func sets(s, root string, b []byte) {
	_ = strings.TrimLeft(s, root)            // want "this one is not a constant"
	_ = strings.TrimRight(s, "-012345678")   // want "leaves out a digit"
	_ = strings.TrimRight(s, "0123456789")
	_ = bytes.Trim(b, "\xef\xbb\xbf")        // want "a byte order mark is a prefix"
	_ = strings.TrimRight(s, "01")
}
