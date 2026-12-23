package cases

import (
	"context"
	"fmt"
	"os/exec"
)

func HitStart(ctx context.Context) error {
	cmd := exec.CommandContext(ctx, "sleep", "1")
	if err := cmd.Start(); err != nil { // hit: startwait
		return fmt.Errorf("start: %w", err)
	}
	return nil
}
