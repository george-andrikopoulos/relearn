package cases

import (
	"bufio"
	"context"
	"database/sql"
	"io"
)

func HitNever(r io.Reader) (n int) {
	s := bufio.NewScanner(r) // hit: forbidigo
	for s.Scan() {           // hit: looperr
		n++
	}
	return n
}

func HitInside(r io.Reader) error {
	s := bufio.NewScanner(r) // hit: forbidigo
	for s.Scan() {           // hit: looperr
		if err := s.Err(); err != nil {
			return err
		}
	}
	return nil
}

func HitRows(ctx context.Context, db *sql.DB) (n int, err error) {
	rows, err := db.QueryContext(ctx, "select 1") // hit: rowserrcheck forbidigo
	if err != nil {
		return 0, err
	}
	defer rows.Close()
	for rows.Next() { // hit: looperr
		n++
	}
	return n, nil
}

func HitDropped(r io.Reader) {
	eachLine(r) // hit: errcheck
}
