package cases

import (
	"errors"
	"fmt"
	"os"
	"sync"
)

func Read(p string) ([]byte, error) {
	b, err := os.ReadFile(p) //nolint:gosec // the caller chose the path
	if err != nil {
		return nil, fmt.Errorf("read config %s: %w", p, err)
	}
	return b, nil
}

func Missing(err error) bool { return errors.Is(err, os.ErrNotExist) }

func Once(once *sync.Once) (b []byte, err error) {
	once.Do(func() { b, err = Read("x") })
	return b, err
}
