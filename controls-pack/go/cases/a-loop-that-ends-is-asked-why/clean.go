package cases

import (
	"context"
	"database/sql"
	"fmt"
	"io"

	"example.com/controls/held"
)

func eachLine(r io.Reader) error { return held.EachLine(r, 1<<20, func(string) error { return nil }) }

func Lines(r io.Reader) (n int, err error) {
	if err := held.EachLine(r, 1<<20, func(string) error { n++; return nil }); err != nil {
		return 0, fmt.Errorf("line %d: %w", n+1, err)
	}
	return n, nil
}

func Names(ctx context.Context, db *sql.DB) ([]string, error) {
	return held.Query(ctx, db, func(r *sql.Rows) (s string, err error) { return s, r.Scan(&s) }, "select name from users")
}
