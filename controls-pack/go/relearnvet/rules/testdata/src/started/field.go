package started

import "os/exec"

// After rclone ee92673e1.
type session struct {
	cmd    *exec.Cmd
	cancel func()
}

func newSession() *session     { return &session{cmd: exec.Command("x")} }
func (s *session) start() error { return s.cmd.Start() } // want "nothing in this package calls cmd.Wait"
func (s *session) close()       { s.cancel(); _ = s.cmd.Process.Kill() }

type watched struct{ child *exec.Cmd }

func (s *watched) start() error { return s.child.Start() }
func (s *watched) close() error { return s.child.Wait() }
