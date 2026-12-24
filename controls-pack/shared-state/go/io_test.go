package fieldcontrols

import (
	"bytes"
	"context"
	"encoding/gob"
	"encoding/json"
	"errors"
	"fmt"
	"log/slog"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

type config struct {
	Host     string
	Password Secret
	password Secret
}

// [R:a-secret-is-a-type-that-will-not-print]: print your whole configuration here, and look for a known value.
func TestPrintingTheConfigurationShowsNoSecret(t *testing.T) {
	const known = "not-a-real-one"
	c := config{"db", NewSecret(known), NewSecret(known)}
	var out bytes.Buffer
	for _, verb := range []string{"%v", "%+v", "%#v", "%s", "%q", "%x", "%d"} {
		fmt.Fprintf(&out, verb+verb+verb, c, &c, c.Password)
	}
	slog.New(slog.NewTextHandler(&out, nil)).Info("start", "config", c, "password", c.Password)
	fmt.Fprint(&out, fmt.Errorf("no answer from %v", c))
	if s := out.String(); strings.Contains(s, known) || strings.Contains(s, fmt.Sprintf("%x", known)) || !strings.Contains(s, "db") {
		t.Fatal("the printed configuration holds the secret, or is empty")
	}
	if c.Password.Reveal() != known || !c.Password.IsSet() || (Secret{}).IsSet() {
		t.Fatal("the secret is lost")
	}
}

// [R:a-stored-secret-is-never-read-back]
func TestAnAnswerCannotCarryASecret(t *testing.T) {
	c := config{Host: "db", Password: NewSecret("not-a-real-one")}
	if out, err := json.Marshal(c); !errors.Is(err, ErrSecret) {
		t.Fatalf("%d bytes, %v", len(out), err)
	}
	if err := gob.NewEncoder(new(bytes.Buffer)).Encode(c); err == nil {
		t.Fatal("gob took it")
	}
	var back config
	if err := json.Unmarshal([]byte(`{"Host":"db","Password":"not-a-real-one"}`), &back); err != nil || !back.Password.IsSet() {
		t.Fatal(err)
	}
}

// [R:a-url-can-hold-a-password]
func FuzzShown(f *testing.F) {
	f.Add("P@SS%ZZ", 0)
	f.Add("P/S?S#S", 1)
	f.Fuzz(func(t *testing.T, secret string, form int) {
		secret = strings.Map(func(r rune) rune {
			if strings.ContainsRune("ABCXYZ@%:/?#&=\\.- ", r) {
				return r
			}
			return 'Q'
		}, secret)
		forms := []string{"https://ci:" + secret + "@h.example:81/x", "https://h.example/x?token=" + secret, "https://" + secret + "@h.example"}
		got := Shown(forms[uint(form)%3])
		if strings.ContainsAny(got, "ABCXYZQ") {
			t.Fatalf("%q shows a part of the password", got)
		}
	})
}

// [R:a-path-prefix-ends-at-a-separator]
func TestASiblingIsOutside(t *testing.T) {
	top, _ := filepath.Abs("/")
	at := func(p string) string { return filepath.Join(top, p) }
	for path, want := range map[string]bool{
		at("tenant1"): true, at("tenant1/a"): true, at("tenant1/..a"): true, at("tenant1234/a"): false, at("tenant"): false,
		at("tenant1") + "/../b": false, "tenant1/a": false, "": false,
	} {
		if Under(path, at("tenant1")) != want || Under(path, at("tenant1")+string(filepath.Separator)) != want {
			t.Errorf("%q: not %v", path, want)
		}
	}
	if Under(at("a"), "") || !Under(at("a"), top) {
		t.Error("the empty folder or the top")
	}
}

// [R:a-wakeup-finds-only-those-who-sleep]: a pause between the test and the sleep, in which the wake comes. The rare
// hang then comes every time.
func TestAWakeBetweenTheTestAndTheSleepIsNotLost(t *testing.T) {
	for _, cancelled := range []bool{false, true} {
		g := NewGate(false)
		ctx, cancel := context.WithCancel(t.Context())
		looked, done := make(chan struct{}, 1), make(chan error, 1)
		go func() {
			done <- g.Wait(ctx, func(open *bool) bool {
				was := *open
				select {
				case looked <- struct{}{}:
				default:
				}
				time.Sleep(20 * time.Millisecond) // the waker runs now
				return was
			})
		}()
		<-looked
		if cancelled {
			cancel()
		} else {
			g.Change(func(open *bool) { *open = true })
		}
		select {
		case err := <-done:
			if (err != nil) != cancelled {
				t.Fatalf("cancelled %v: %v", cancelled, err)
			}
		case <-time.After(5 * time.Second):
			t.Fatalf("cancelled %v: it sleeps on", cancelled)
		}
		cancel()
	}
}
