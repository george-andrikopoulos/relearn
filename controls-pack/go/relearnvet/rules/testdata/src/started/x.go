package started

import (
	"os/exec"
	"time"
)

type server struct{ cmd *exec.Cmd }

func lost() error {
	cmd := exec.Command("x")
	return cmd.Start() // want "nothing calls cmd.Wait"
}

func killed() {
	cmd := exec.Command("x")
	if cmd.Start() == nil { // want "nothing calls cmd.Wait"
		time.Sleep(1)
		cmd.Process.Kill()
	}
}

func waits() error {
	cmd := exec.Command("x")
	if err := cmd.Start(); err != nil {
		return err
	}
	return cmd.Wait()
}

func inGoroutine() error {
	cmd := exec.Command("x")
	if err := cmd.Start(); err != nil {
		return err
	}
	go func() { cmd.Wait() }()
	return nil
}

func given() (*exec.Cmd, error) {
	cmd := exec.Command("x")
	return cmd, cmd.Start()
}

func kept(s *server) error {
	cmd := exec.Command("x")
	s.cmd = cmd
	return cmd.Start()
}

func param(cmd *exec.Cmd) error { return cmd.Start() }
