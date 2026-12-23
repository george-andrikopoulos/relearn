package cases

import (
	"fmt"
	"io"
	"log/slog"
	"os"
	"strings"
	"sync"
)

func HitIgnored(f *os.File) {
	f.Sync()      // hit: errcheck
	_ = f.Close() // hit: errcheck
}

func HitBare(p string) ([]byte, error) {
	b, err := os.ReadFile(p)
	if err != nil {
		return nil, err // hit: wrapcheck
	}
	return b, nil
}

func HitFlat(err error) error { return fmt.Errorf("read: %v", err) } // hit: errorlint

func HitEqual(err error) bool { return err == io.ErrUnexpectedEOF } // hit: errorlint

func HitText(err error) bool { return strings.Contains(err.Error(), "not found") } // hit: errtext

func HitEmpty(err error) error { return fmt.Errorf("%w", err) } // hit: errtext

func HitNil(p string) error {
	if _, err := os.Stat(p); err != nil {
		return nil // hit: nilerr
	}
	return nil
}

func HitShadow(once *sync.Once) (err error) {
	once.Do(func() {
		_, err := os.ReadFile("x") // hit: govet/shadow
		slog.Error("read", "error", err)
	})
	return err
}

func HitTwice(err error) error {
	if err != nil {
		slog.Error("failed", "error", err) // hit: logandreturn
		return fmt.Errorf("work: %w", err)
	}
	return nil
}
