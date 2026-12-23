package cases

import (
	"context"
	"fmt"
	"io"
	"os/exec"
)

func Start(ctx context.Context, w io.Writer) error {
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	cmd := exec.CommandContext(ctx, "sleep", "1")
	out, err := cmd.StdoutPipe()
	if err != nil {
		return fmt.Errorf("pipe: %w", err)
	}
	if err = cmd.Start(); err != nil {
		return fmt.Errorf("start: %w", err)
	}
	if _, err = io.Copy(w, out); err != nil {
		cancel()
	}
	if waitErr := cmd.Wait(); waitErr != nil {
		return fmt.Errorf("sleep: %w (copy: %w)", waitErr, err)
	}
	if err != nil {
		return fmt.Errorf("copy: %w", err)
	}
	return nil
}
