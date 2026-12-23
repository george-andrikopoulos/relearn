package claim

import (
	"bytes"
	"io"
	"net/http"
	"strconv"
)

// After go-redis ea914d1 and rclone efc8adb0e.
func reply(line string, r io.Reader) ([]byte, error) {
	n, err := strconv.Atoi(line)
	if err != nil {
		return nil, err
	}
	b := make([]byte, n+2) // want "nothing compared it"
	_, err = io.ReadFull(r, b)
	return b, err
}

func part(r *http.Request) (b bytes.Buffer) {
	b.Grow(int(r.ContentLength)) // want "nothing compared it"
	return b
}

func limited(r *http.Request) (b bytes.Buffer) {
	if r.ContentLength < 0 || r.ContentLength > 1<<20 {
		return b
	}
	b.Grow(int(r.ContentLength))
	return b
}
