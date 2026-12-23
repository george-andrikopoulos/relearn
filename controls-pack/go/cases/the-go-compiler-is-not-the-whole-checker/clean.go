package cases

import (
	"fmt"
	"os"
)

func Remove(p string) error {
	if err := os.Remove(p); err != nil {
		return fmt.Errorf("remove %s: %w", p, err)
	}
	return nil
}
