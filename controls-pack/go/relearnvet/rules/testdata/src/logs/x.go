package logs

import (
	"fmt"
	"log"
	"log/slog"
)

func bad(err error) error {
	if err != nil {
		log.Printf("failed: %v", err) // want `err is logged here and returned on line 12`
		return fmt.Errorf("x: %w", err)
	}
	if err != nil {
		slog.Error("failed", "error", err) // want `err is logged here`
		return err
	}
	return nil
}

func good(err error) error {
	if err != nil {
		log.Print(err)
		return nil
	}
	if err != nil {
		return err
	}
	if err != nil {
		slog.Debug("a trace, off by default", "error", err)
		return err
	}
	log.Print("done")
	return nil
}
