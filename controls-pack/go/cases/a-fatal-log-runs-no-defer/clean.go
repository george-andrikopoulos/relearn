package cases

import (
	"errors"
	"fmt"
	"os"
)

func Run() (err error) {
	dir, err := os.MkdirTemp("", "job")
	if err != nil {
		return fmt.Errorf("make a folder: %w", err)
	}
	defer func() { err = errors.Join(err, os.RemoveAll(dir)) }()
	if err := os.WriteFile(dir+"/x", nil, 0o600); err != nil {
		return fmt.Errorf("write: %w", err)
	}
	return nil
}
