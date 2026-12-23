package held

import (
	"bytes"
	"context"
	json "encoding/json/v2"
	"errors"
	"fmt"
	"log/slog"
	"net/http"
	"time"
)

// Handler gives its answer back and never sees the writer, so it cannot answer and then go on, and it cannot
// answer twice.
//
//	[R:an-error-answer-ends-the-handler]
type Handler func(*http.Request) (Answer, error)

// Answer is what a Handler gives back. Only the functions of this package make one.
type Answer struct {
	status int
	kind   string
	body   []byte
	stream func(http.ResponseWriter) error
}

// Refusal is an error that the client may read.
type Refusal struct {
	status int
	text   string
	cause  error
}

func (r *Refusal) Error() string { return fmt.Sprintf("%d %s", r.status, r.text) }
func (r *Refusal) Unwrap() error { return r.cause }

// Refuse makes a Refusal. The cause goes to the log and not to the client.
func Refuse(status int, text string, cause error) *Refusal { return &Refusal{status, text, cause} }

// JSON builds the whole body first, so a value that cannot be encoded is an error and not half an answer.
func JSON(status int, v any) (Answer, error) {
	b, err := json.Marshal(v)
	if err != nil {
		return Answer{}, fmt.Errorf("encode %T: %w", v, err)
	}
	return Answer{status: status, kind: "application/json", body: b}, nil
}

// Text is a plain answer.
func Text(status int, s string) Answer {
	return Answer{status: status, kind: "text/plain; charset=utf-8", body: []byte(s)}
}

// Stream answers 200 with whatever f writes. When f fails, the connection ends, because the status has gone.
func Stream(kind string, f func(http.ResponseWriter) error) Answer {
	return Answer{status: http.StatusOK, kind: kind, stream: f}
}

// ServeHTTP is the one place that writes a status.
func (h Handler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	a, err := h(r)
	if err != nil {
		slog.ErrorContext(r.Context(), "request refused", "path", r.URL.Path, "error", err)
		a = Text(http.StatusInternalServerError, "internal error")
		if ref, ok := errors.AsType[*Refusal](err); ok {
			a = Text(ref.status, ref.text)
		}
	}
	if a.status == 0 {
		a = Text(http.StatusInternalServerError, "internal error")
	}
	w.Header().Set("Content-Type", a.kind)
	w.WriteHeader(a.status)
	if a.stream != nil {
		err = a.stream(w)
	} else {
		_, err = w.Write(a.body)
	}
	if err != nil {
		slog.ErrorContext(r.Context(), "answer broken off", "path", r.URL.Path, "error", err)
		panic(http.ErrAbortHandler)
	}
}

// Recorder is a writer that remembers its status and keeps the abilities of the writer inside.
//
//	[R:a-wrapped-writer-keeps-its-abilities]
type Recorder struct {
	http.ResponseWriter
	status int
}

// Record wraps w.
func Record(w http.ResponseWriter) *Recorder { return &Recorder{w, http.StatusOK} }

// Status is the status that was sent, 200 when the handler only wrote.
func (r *Recorder) Status() int { return r.status }

// WriteHeader remembers the status.
func (r *Recorder) WriteHeader(status int) {
	r.status = status
	r.ResponseWriter.WriteHeader(status)
}

// Unwrap lets http.ResponseController reach the writer inside.
func (r *Recorder) Unwrap() http.ResponseWriter { return r.ResponseWriter }

// Call is one request. Its body is bytes and not a reader, so every attempt can send all of it.
//
//	[R:a-second-try-needs-a-new-body]
type Call struct {
	Method string
	URL    string
	Header http.Header
	Body   []byte
}

// Client has a time limit and a size limit, reads and closes every body, and gives an error for every status
// that is not 2xx.
//
//	[R:an-http-call-has-a-timeout-and-closes-its-body]
type Client struct {
	http  *http.Client
	limit int64
}

// StatusError is an answer that is not 2xx.
type StatusError struct {
	Code int
	Body []byte
}

func (e *StatusError) Error() string { return fmt.Sprintf("status %d", e.Code) }

// NewClient refuses to make a client without limits.
func NewClient(timeout time.Duration, limit int64) (*Client, error) {
	if timeout <= 0 || limit <= 0 {
		return nil, fmt.Errorf("timeout %v, limit %d: %w", timeout, limit, ErrRange)
	}
	return &Client{http: &http.Client{Timeout: timeout}, limit: limit}, nil
}

// Do sends the call at most tries times while there is no answer, and waits longer before each new try. Ask
// for more than one try only when the call may act twice.
func (c *Client) Do(ctx context.Context, call Call, tries int) ([]byte, error) {
	wait := 100 * time.Millisecond
	for try := 1; ; try++ {
		b, err := c.once(ctx, call)
		if _, answered := errors.AsType[*StatusError](err); err == nil || answered || try >= tries {
			return b, err
		}
		select {
		case <-ctx.Done():
			return nil, errors.Join(err, context.Cause(ctx))
		case <-time.After(wait):
			wait = min(2*wait, 5*time.Second)
		}
	}
}

func (c *Client) once(ctx context.Context, call Call) (_ []byte, err error) {
	req, err := http.NewRequestWithContext(ctx, call.Method, call.URL, bytes.NewReader(call.Body))
	if err != nil {
		return nil, fmt.Errorf("build request: %w", err)
	}
	for k, v := range call.Header {
		req.Header[k] = append([]string(nil), v...)
	}
	resp, err := c.http.Do(req)
	if err != nil {
		return nil, fmt.Errorf("%s %s: %w", call.Method, call.URL, err)
	}
	defer func() { err = errors.Join(err, resp.Body.Close()) }()
	b, err := ReadAtMost(resp.Body, c.limit)
	if err != nil {
		return nil, fmt.Errorf("%s %s: %w", call.Method, call.URL, err)
	}
	if resp.StatusCode < 200 || resp.StatusCode > 299 {
		return nil, fmt.Errorf("%s %s: %w", call.Method, call.URL, &StatusError{resp.StatusCode, b})
	}
	return b, nil
}
