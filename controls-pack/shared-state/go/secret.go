package fieldcontrols

import (
	"errors"
	"fmt"
	"log/slog"
	"net/url"
)

// Secret is [R:a-secret-is-a-type-that-will-not-print]. The text is behind a pointer, so printing the fields of a
// struct shows an address also where the field that holds it is not exported and no method is called. Encoding it is
// an error, so no answer, event or export carries it: [R:a-stored-secret-is-never-read-back]. It is no string, so
// exec.Command does not take it: [R:a-secret-is-not-an-argument].
type Secret struct{ text *string }

// ErrSecret is what every encoder gets.
var ErrSecret = errors.New("a secret is not encoded; send whether it is set")

// NewSecret keeps the text where the value enters.
func NewSecret(text string) Secret { return Secret{&text} }

// Reveal is the one way to the text, so that a search finds each use.
func (s Secret) Reveal() string {
	if s.text == nil {
		return ""
	}
	return *s.text
}

// IsSet is what an answer may say.
func (s Secret) IsSet() bool { return s.text != nil && *s.text != "" }

// Format serves every verb: %v, %+v, %#v, %s, %q, %x.
func (s Secret) Format(f fmt.State, _ rune) { _, _ = f.Write([]byte("Secret(***)")) }

// LogValue is for log/slog.
func (s Secret) LogValue() slog.Value { return slog.StringValue("Secret(***)") }

// MarshalText stops JSON, XML and most YAML and TOML encoders.
func (s Secret) MarshalText() ([]byte, error) { return nil, ErrSecret }

// GobEncode stops encoding/gob.
func (s Secret) GobEncode() ([]byte, error) { return nil, ErrSecret }

// UnmarshalText reads it from the configuration.
func (s *Secret) UnmarshalText(b []byte) error { *s = NewSecret(string(b)); return nil }

// Shown is [R:a-url-can-hold-a-password]: scheme and host, and nothing at all of a text that does not parse.
func Shown(address string) string {
	u, err := url.Parse(address)
	if err != nil || u.Scheme == "" || u.Host == "" {
		return "(an address that is not shown)" // the error quotes the text
	}
	// An unescaped `/`, `?` or `#` in the password ends the host too early, and the `@` is left behind.
	for _, c := range u.EscapedPath() + u.RawQuery + u.EscapedFragment() {
		if c == '@' {
			return "(an address that is not shown)"
		}
	}
	return u.Scheme + "://" + u.Host
}
