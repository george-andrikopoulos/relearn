package loop

import (
	"bufio"
	"database/sql"
	"io"
)

func never(r io.Reader) (n int) {
	s := bufio.NewScanner(r)
	for s.Scan() { // want `nothing after this loop calls s.Err`
		n++
	}
	return n
}

func inside(r io.Reader) (n int) {
	s := bufio.NewScanner(r)
	for s.Scan() { // want `nothing after this loop calls s.Err`
		if s.Err() != nil {
			return 0
		}
		n++
	}
	return n
}

func given(s *bufio.Scanner) {
	for s.Scan() { // want `nothing after this loop calls s.Err`
	}
}

func rows(rs *sql.Rows) error {
	for rs.Next() { // want `nothing after this loop calls rs.Err`
	}
	return nil
}

func after(s *bufio.Scanner) error {
	for s.Scan() {
	}
	return s.Err()
}

func handedOn(s *bufio.Scanner) (*bufio.Scanner, error) {
	for s.Scan() { // want `nothing after this loop calls s.Err`
	}
	return s, nil
}

func inTheBody(s *bufio.Scanner) {
	for { // want `nothing after this loop calls s.Err`
		if !s.Scan() {
			break
		}
	}
}

func one(rs *sql.Rows) (found bool) {
	if rs.Next() { // want `nothing after this loop calls rs.Err`
		found = true
	}
	return found
}

func each(all []io.Reader) error {
	for _, r := range all {
		s := bufio.NewScanner(r)
		for s.Scan() {
		}
		if err := s.Err(); err != nil {
			return err
		}
	}
	return nil
}

func deferred(rs *sql.Rows) (err error) {
	defer func() { err = rs.Err() }()
	for rs.Next() {
	}
	return nil
}

func noErr(d interface{ Next() bool }) {
	for d.Next() {
	}
}
