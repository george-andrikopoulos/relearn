package held

import (
	"bufio"
	"bytes"
	"context"
	"database/sql"
	"encoding/json/jsontext"
	json "encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"math"
	"reflect"
	"strings"
)

// The refusals.
var (
	ErrTooLong  = errors.New("longer than the limit")
	ErrRange    = errors.New("out of range")
	ErrMissing  = errors.New("required field is missing")
	ErrAnyField = errors.New("a field of an interface type turns a large integer into a float64; give it a type")
)

// ReadAtMost reads to the end, and refuses more than limit bytes.
//
//	[R:an-announced-length-is-a-claim]
func ReadAtMost(r io.Reader, limit int64) ([]byte, error) {
	if limit < 0 || limit == math.MaxInt64 {
		return nil, fmt.Errorf("limit %d: %w", limit, ErrRange)
	}
	b, err := io.ReadAll(io.LimitReader(r, limit+1))
	if err != nil {
		return nil, fmt.Errorf("read: %w", err)
	}
	if int64(len(b)) > limit {
		return nil, fmt.Errorf("%d bytes: %w", limit, ErrTooLong)
	}
	return b, nil
}

// ReadAnnounced reads the length that the other side announced. It refuses more than limit, and memory grows
// with the bytes that arrive and not with the claim.
func ReadAnnounced(r io.Reader, announced, limit uint64) ([]byte, error) {
	if announced > limit || announced > math.MaxInt64 {
		return nil, fmt.Errorf("%d bytes announced, limit %d: %w", announced, limit, ErrTooLong)
	}
	var b bytes.Buffer
	if _, err := io.CopyN(&b, r, int64(announced)); err != nil {
		if errors.Is(err, io.EOF) {
			err = io.ErrUnexpectedEOF
		}
		return nil, fmt.Errorf("%d of %d bytes: %w", b.Len(), announced, err)
	}
	return b.Bytes(), nil
}

// EachLine gives f every whole line of at most limit bytes. A read that breaks, and a line that is too long,
// are its error, and f never sees the piece of a line before a break.
//
//	[R:a-loop-that-ends-is-asked-why]
func EachLine(r io.Reader, limit int, f func(line string) error) error {
	s := bufio.NewScanner(r)
	s.Buffer(nil, limit)
	last, any := "", false
	for s.Scan() {
		if any {
			if err := f(last); err != nil {
				return err
			}
		}
		last, any = s.Text(), true
	}
	if err := s.Err(); err != nil {
		return fmt.Errorf("read lines: %w", err)
	}
	if any {
		return f(last)
	}
	return nil
}

// Querier is a *sql.DB, a *sql.Tx or a *sql.Conn.
type Querier interface {
	QueryContext(ctx context.Context, query string, args ...any) (*sql.Rows, error)
}

// Query gives every row, or an error and no rows.
//
//	[R:a-loop-that-ends-is-asked-why]
func Query[T any](ctx context.Context, db Querier, scan func(*sql.Rows) (T, error), query string, args ...any) (_ []T, err error) {
	rows, err := db.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, fmt.Errorf("query: %w", err)
	}
	defer func() { err = errors.Join(err, rows.Close()) }()
	var all []T
	for rows.Next() {
		v, err := scan(rows)
		if err != nil {
			return nil, fmt.Errorf("row %d: %w", len(all)+1, err)
		}
		all = append(all, v)
	}
	if err := rows.Err(); err != nil {
		return nil, fmt.Errorf("after row %d: %w", len(all), err)
	}
	return all, nil
}

// Decode reads one JSON value of at most limit bytes. It refuses an unknown name, a name in another case, a
// name that comes twice, anything after the value, and an absent or null field, unless the field is a pointer
// or its tag says omitempty or omitzero. When *T has a Check method, Decode calls it.
//
//	[R:decoded-json-is-not-validated]
func Decode[T any](r io.Reader, limit int64) (T, error) {
	var v, zero T
	b, err := ReadAtMost(r, limit)
	if err != nil {
		return zero, err
	}
	if err := json.Unmarshal(b, &v, json.RejectUnknownMembers(true)); err != nil {
		return zero, fmt.Errorf("decode %T: %w", v, err)
	}
	if err := present(b, reflect.TypeFor[T](), "$"); err != nil {
		return zero, fmt.Errorf("decode %T: %w", v, err)
	}
	if c, ok := any(&v).(interface{ Check() error }); ok {
		if err := c.Check(); err != nil {
			return zero, fmt.Errorf("decode %T: %w", v, err)
		}
	}
	return v, nil
}

func ownDecoder(t reflect.Type) bool {
	p := reflect.PointerTo(t)
	for _, m := range []string{"UnmarshalJSON", "UnmarshalJSONFrom", "UnmarshalText"} {
		if _, ok := p.MethodByName(m); ok {
			return true
		}
	}
	return false
}

func present(raw jsontext.Value, t reflect.Type, at string) error {
	if raw.Kind() == 'n' && t.Kind() != reflect.Pointer {
		return fmt.Errorf("%s is null: %w", at, ErrMissing)
	}
	for t.Kind() == reflect.Pointer {
		if raw.Kind() == 'n' {
			return nil
		}
		t = t.Elem()
	}
	if ownDecoder(t) {
		return nil
	}
	switch t.Kind() { //nolint:exhaustive // no other kind holds a field
	case reflect.Interface:
		return fmt.Errorf("%s: %w", at, ErrAnyField)
	case reflect.Struct:
		var got map[string]jsontext.Value
		if err := json.Unmarshal(raw, &got); err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		return presentFields(got, t, at)
	case reflect.Slice, reflect.Array:
		if t.Elem().Kind() == reflect.Uint8 {
			return nil
		}
		var got []jsontext.Value
		if err := json.Unmarshal(raw, &got); err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		for i, r := range got {
			if err := present(r, t.Elem(), fmt.Sprintf("%s[%d]", at, i)); err != nil {
				return err
			}
		}
	case reflect.Map:
		var got map[string]jsontext.Value
		if err := json.Unmarshal(raw, &got); err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		for k, r := range got {
			if err := present(r, t.Elem(), at+"."+k); err != nil {
				return err
			}
		}
	}
	return nil
}

func presentFields(got map[string]jsontext.Value, t reflect.Type, at string) error {
	for f := range t.Fields() {
		tag, tagged := f.Tag.Lookup("json")
		name, options, _ := strings.Cut(tag, ",")
		if name == "-" && options == "" || !f.IsExported() && !f.Anonymous {
			continue
		}
		if f.Anonymous && !tagged {
			e := f.Type
			if e.Kind() == reflect.Pointer {
				e = e.Elem()
			}
			if e.Kind() == reflect.Struct {
				if err := presentFields(got, e, at); err != nil {
					return err
				}
				continue
			}
		}
		if name == "" {
			name = f.Name
		}
		raw, ok := got[name]
		switch {
		case ok:
			if err := present(raw, f.Type, at+"."+name); err != nil {
				return err
			}
		case f.Type.Kind() == reflect.Interface:
			return fmt.Errorf("%s.%s: %w", at, name, ErrAnyField)
		case f.Type.Kind() != reflect.Pointer && !strings.Contains(options, "omitempty") && !strings.Contains(options, "omitzero"):
			return fmt.Errorf("%s.%s: %w", at, name, ErrMissing)
		}
	}
	return nil
}

// Integer is any integer type.
type Integer interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~uintptr
}

// To converts, and refuses a number that does not fit.
//
//	[R:an-integer-conversion-wraps-silently]
func To[T, F Integer](n F) (T, error) {
	t := T(n)
	if F(t) != n || (t < 0) != (n < 0) {
		return 0, fmt.Errorf("%d as %T: %w", n, t, ErrRange)
	}
	return t, nil
}

// Add refuses a sum that wraps.
func Add[T Integer](a, b T) (T, error) {
	s := a + b
	if (b >= 0) != (s >= a) {
		return 0, fmt.Errorf("%d + %d as %T: %w", a, b, a, ErrRange)
	}
	return s, nil
}

// Sub refuses a difference that wraps.
func Sub[T Integer](a, b T) (T, error) {
	d := a - b
	if (b >= 0) != (d <= a) {
		return 0, fmt.Errorf("%d - %d as %T: %w", a, b, a, ErrRange)
	}
	return d, nil
}

// Mul refuses a product that wraps.
func Mul[T Integer](a, b T) (T, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	m := a * b
	if m/b != a || (m < 0) != ((a < 0) != (b < 0)) {
		return 0, fmt.Errorf("%d * %d as %T: %w", a, b, a, ErrRange)
	}
	return m, nil
}
