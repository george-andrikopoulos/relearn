package cases

import (
	"fmt"
	"time"

	"example.com/controls/cases/a-zero-value-is-a-state/ids"
)

func greet(u ids.UserID) string { return "hello " + u.String() }

func Greet(s string) (string, error) {
	u, err := ids.ParseUserID(s)
	if err != nil {
		return "", fmt.Errorf("greet: %w", err)
	}
	return greet(u), nil
}

func Same(a, b time.Time) bool { return a.Equal(b) }
