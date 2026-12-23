package cases

import (
	"errors"
	"fmt"
	"os"
)

func write(p string) (err error) {
	f, err := os.Create(p) //nolint:gosec // the caller chose the path
	if err != nil {
		return fmt.Errorf("create %s: %w", p, err)
	}
	defer func() { err = errors.Join(err, f.Close()) }()
	if _, err := f.WriteString("x"); err != nil {
		return fmt.Errorf("write %s: %w", p, err)
	}
	return nil
}

func Loop(paths []string) (err error) {
	defer func() { report(err) }()
	for _, p := range paths {
		if err := write(p); err != nil {
			return err
		}
	}
	return nil
}
